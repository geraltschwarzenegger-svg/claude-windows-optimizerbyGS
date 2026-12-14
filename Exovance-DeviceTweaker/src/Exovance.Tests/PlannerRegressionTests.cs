using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Optimization;
using Xunit;

namespace Exovance.Tests;

public sealed class PlannerRegressionTests
{
    private static PciDeviceSnapshot Device => new(
        @"PCI\VEN_10DE&DEV_2882\4&1&0&0008", "GPU", DeviceCategory.Gpu, GpuClass.Discrete,
        0x10DE, 0x2882, new PciLocationInfo(0, 1, 0, 0), MsiCapability.MsiX, false, 3, 16, false,
        [], 0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined, PowerSavingSupportState.Unsupported);

    private static CpuTopologySnapshot Cpu => CpuTopologyBuilder.Build(CpuVendor.Intel, "Synthetic",
        Enumerable.Range(0, 8).Select(i => new RawLogicalCpuDescriptor(0, i, i, 0, 0, 8388608, 0)).ToArray(),
        null, "Synthetic");

    [Theory]
    [InlineData(OptimizationProfile.Standard)]
    [InlineData(OptimizationProfile.Compact)]
    public void Auto_OnlyProposesAffinityForEligiblePciAndPreservesMsi(OptimizationProfile profile)
    {
        var devices = new[]
        {
            Device,
            Device with { Category = DeviceCategory.Network, InstanceId = @"USB\VID_1234&PID_5678\1" },
            Device with { Category = DeviceCategory.Storage, InstanceId = @"PCI\VEN_1234&DEV_1234\2" },
            Device with { AffinityGroup = 1, InstanceId = @"PCI\VEN_1234&DEV_1234\3" },
            Device with { Category = DeviceCategory.Network, InstanceId = @"SWD\WINTUN\4" }
        };

        var result = new UnifiedOptimizationPlanner().BuildPlan("id", profile, Cpu, devices, new Dictionary<string, StateValue>());
        Assert.Equal(4, result.Decisions.Count(d => d.Skipped));
        Assert.False(result.Decisions.Single(d => !d.Skipped).EnableMsi);
        Assert.Equal(3, result.ExecutionPlan.Entries.Count);
        Assert.All(result.ExecutionPlan.Entries, entry =>
        {
            Assert.Equal(Device.InstanceId, entry.Target.DeviceInstanceId);
            Assert.EndsWith(@"\Affinity Policy", entry.Target.KeyPath, StringComparison.Ordinal);
        });
    }

    [Fact]
    public void Auto_MissingGroupZeroOrFallbackNeverGuessesMasks()
    {
        var cpu = Cpu;
        var nic = Device with { Category = DeviceCategory.Network };
        foreach (var unreliable in new[]
        {
            cpu with { LogicalCpus = [], Group0LogicalCount = 0 },
            cpu with { TopologySource = "Environment.ProcessorCount fallback" },
            cpu with { LogicalCpus = [cpu.LogicalCpus[0]], Group0LogicalCount = 1 }
        })
        {
            var result = new UnifiedOptimizationPlanner().BuildPlan("id", OptimizationProfile.Standard, unreliable, [nic],
                new Dictionary<string, StateValue>());
            Assert.Empty(result.ExecutionPlan.Entries);
            Assert.True(Assert.Single(result.Decisions).Skipped);
        }
    }

    [Fact]
    public void AutoAudit_UnknownRegistryReadsAreNotAligned()
    {
        var target = new SettingTarget(Device.InstanceId,
            $@"SYSTEM\CurrentControlSet\Enum\{Device.InstanceId}\Device Parameters\Interrupt Management\Affinity Policy",
            "DevicePriority");
        var planner = new UnifiedOptimizationPlanner();
        var states = planner.BuildPlan("id", OptimizationProfile.Standard, Cpu, [Device], new Dictionary<string, StateValue>())
            .ExecutionPlan.Entries.ToDictionary(e => e.Target.CanonicalId, e => e.Proposed, StringComparer.Ordinal);
        states[target.CanonicalId] = StateValue.Unknown("Access denied");
        var report = AutoAuditEngine.Generate(planner, OptimizationProfile.Standard, Cpu, [Device], states);
        Assert.Equal(0, report.AlignedDevices);
        Assert.Contains("Blocked", Assert.Single(report.Findings).RecommendedSummary, StringComparison.Ordinal);
    }

    [Fact]
    public void Manual_PriorityOnlyPreservesAbsentMsiAndNonstandardLimit()
    {
        var edit = new ManualDeviceEdit(Device, false, 3, Device.IrqPolicy, IrqPriority.High, null);
        var result = ManualEditPlanBuilder.BuildPlan("id", 8, [edit], new Dictionary<string, StateValue>());
        Assert.True(result.IsValid);
        var entry = Assert.Single(result.Plan!.Entries);
        Assert.Equal("DevicePriority", entry.Target.ValueName);
        Assert.Equal(StateValue.Dword(3), entry.Proposed);
    }

    [Fact]
    public void Manual_DoesNotMapAnotherProcessorGroupToGroupZero()
    {
        var edit = new ManualDeviceEdit(Device with { AffinityGroup = 1 }, false, 3,
            IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, 2);
        var result = ManualEditPlanBuilder.BuildPlan("id", 8, [edit], new Dictionary<string, StateValue>());
        Assert.False(result.IsValid);
        Assert.Null(result.Plan);
    }

    [Fact]
    public void Rss_CustomBoundsConflictWithBalancedProfileOnly()
    {
        Assert.False(SafetyValidators.ValidateRssConfiguration(0, 7, 2, 2, 8, 6, true).IsValid);
        Assert.True(SafetyValidators.ValidateRssConfiguration(0, 7, 2, 2, 8, 5, true).IsValid);
        Assert.False(SafetyValidators.ValidateRssConfiguration(0, 7, 2, 2, 8, 0, true).IsValid);
    }

    [Fact]
    public void State_RetainsExactBackupBytesAndTextWhileComparingAffinityByValue()
    {
        var raw = new byte[] { 4, 0, 0, 0 };
        var snapshot = StateValue.Binary(raw);
        raw[0] = 8;
        Assert.Equal(new byte[] { 4, 0, 0, 0 }, snapshot.BinaryValue);
        Assert.Equal(StateValue.FromAffinityMask(4), snapshot);
        Assert.Equal(4UL, snapshot.TryAsAffinityMask());
        Assert.Equal(" 2 ", StateValue.Text(" 2 ").StringValue);
    }

    [Fact]
    public void Auto_MultipleGroupsAreReadOnly()
    {
        var cpu = Cpu with { ProcessorGroupCount = 2, IsMultiGroup = true };
        var plan = new UnifiedOptimizationPlanner().BuildPlan("id", OptimizationProfile.Standard, cpu, [Device],
            new Dictionary<string, StateValue>());
        Assert.Contains("Multiple processor groups", plan.ProfileComparisonNote, StringComparison.Ordinal);
        Assert.Empty(plan.ExecutionPlan.Entries);
    }

    [Fact]
    public void Auto_PreservedStorageAffinityAlsoVisibleInPreview()
    {
        var drive = Device with { Category = DeviceCategory.Storage, AffinityMask = 4, IrqPolicy = IrqPolicy.SpecifiedProcessors };
        var result = new UnifiedOptimizationPlanner().BuildPlan("id", OptimizationProfile.Standard, Cpu, [drive],
            new Dictionary<string, StateValue>());
        Assert.Empty(result.ExecutionPlan.Entries);
        var map = CoreMapAnalyzer.BuildFromPlannedDecisions(Cpu, result);
        Assert.False(Assert.Single(map.Cells[2].Assignments).IsPlannedOverlay);
    }

    [Fact]
    public void Auto_DwordMaskRemainsAlignedWithoutTypeConversion()
    {
        var target = new SettingTarget(Device.InstanceId,
            $@"SYSTEM\CurrentControlSet\Enum\{Device.InstanceId}\Device Parameters\Interrupt Management\Affinity Policy",
            "AssignmentSetOverride");
        var states = new Dictionary<string, StateValue> { [target.CanonicalId] = StateValue.Dword(0xC0) };
        var result = new UnifiedOptimizationPlanner().BuildPlan("id", OptimizationProfile.Standard, Cpu, [Device], states);
        Assert.Equal(PlanChangeKind.NoChange, result.ExecutionPlan.Entries.Single(e => e.Target == target).Kind);
        Assert.Equal(0xC0UL, states[target.CanonicalId].TryAsAffinityMask());
        Assert.Equal(1UL << 40, StateValue.Qword(1UL << 40).TryAsAffinityMask());
    }

    [Fact]
    public void Manual_RssOnlyPreservesDwordWithoutCreatingInterruptOverrides()
    {
        const string key = @"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}\0007";
        var nic = new NetworkAdapterSnapshot(Device.InstanceId, "{1}", "NIC", "nic.sys", "1",
            NetworkDriverModel.NetAdapterCx, "Synthetic", false, null, false,
            new RssState(true, 4, 0, 7, 2, 2), null, false, [], PowerSavingSupportState.Unsupported,
            MsiCapability.None, false, null, null, false, 0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined,
            ClassRegistryPath: key);
        var dev = Device with { Category = DeviceCategory.Network, GpuClass = GpuClass.Unknown, NetworkDetails = nic };
        var edit = new ManualDeviceEdit(dev, false, 3, dev.IrqPolicy, dev.IrqPriority, null,
            new ManualRssEdit(RssEditMode.Disabled, null, null, null, null, null));
        var target = new SettingTarget(dev.InstanceId, key, "*RSS", OperationKind.NetworkRssValue);
        var result = ManualEditPlanBuilder.BuildPlan("id", 8, [edit],
            new Dictionary<string, StateValue> { [target.CanonicalId] = StateValue.Dword(1) });
        Assert.True(result.IsValid);
        var entry = Assert.Single(result.Plan!.Entries);
        Assert.Equal(target, entry.Target);
        Assert.Equal(StateValue.Dword(0), entry.Proposed);
    }

    [Fact]
    public void Manual_MaskOnlyKeepsPolicyAsReadOnlyPrecondition()
    {
        var dev = Device with { IrqPolicy = IrqPolicy.SpecifiedProcessors, AffinityMask = 4 };
        var edit = new ManualDeviceEdit(dev, false, 3, dev.IrqPolicy, dev.IrqPriority, 8);
        var target = new SettingTarget(dev.InstanceId,
            $@"SYSTEM\CurrentControlSet\Enum\{dev.InstanceId}\Device Parameters\Interrupt Management\Affinity Policy", "DevicePolicy");
        var states = new Dictionary<string, StateValue> { [target.CanonicalId] = StateValue.Dword(4) };
        var valid = ManualEditPlanBuilder.BuildPlan("id", 8, [edit], states);
        Assert.True(valid.IsValid);
        Assert.Equal(1, valid.Plan!.ActualChangesCount);
        Assert.Equal(PlanChangeKind.NoChange, valid.Plan.Entries.Single(e => e.Target == target).Kind);
        states[target.CanonicalId] = StateValue.Absent();
        Assert.False(ManualEditPlanBuilder.BuildPlan("id", 8, [edit], states).IsValid);
    }
}
