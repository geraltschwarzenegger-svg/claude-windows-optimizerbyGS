using Exovance.Core;
using Exovance.Diagnostics;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Irq;
using Exovance.Optimization;
using Exovance.Recovery;
using Exovance.UI;
using Xunit;

namespace Exovance.Tests;

[Collection("WinFormsGui")]
public sealed class Version002Tests
{
    private static readonly CpuTopologySnapshot Cpu = CpuTopologyBuilder.Build(CpuVendor.Intel, "i7 8C/16T",
        Enumerable.Range(0, 16).Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, 0, 16777216, 0)).ToArray(), null, "Synthetic");

    private static PciDeviceSnapshot Device(DeviceCategory category, int index) => new(
        $@"PCI\VEN_10DE&DEV_2882\4&1&0&00{index:D2}", category.ToString(), category,
        category == DeviceCategory.Gpu ? GpuClass.Discrete : GpuClass.Unknown, 0x10DE, 0x2882,
        new PciLocationInfo(0, 1, 0, index), MsiCapability.Msi, true, null, 32, true, [1],
        0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unknown);

    private static readonly PciDeviceSnapshot[] Devices = [
        Device(DeviceCategory.Gpu, 0), Device(DeviceCategory.UsbXhci, 1),
        Device(DeviceCategory.Network, 2), Device(DeviceCategory.Audio, 3), Device(DeviceCategory.Audio, 4)
    ];

    private static OptimizationPlanResult Build(OptimizationProfile profile, PciDeviceSnapshot[]? devices = null,
        Dictionary<string, StateValue>? states = null) =>
        new UnifiedOptimizationPlanner().BuildPlan("test", profile, Cpu, devices ?? Devices, states ?? []);

    [Fact]
    public void Standard_SeparatesRealtekAndTwoAudioControllers()
    {
        var result = Build(OptimizationProfile.Standard);
        var map = CoreMapAnalyzer.BuildFromPlannedDecisions(Cpu, result);
        Assert.Equal(6, map.PinnedCoreCount);
        Assert.Equal(0, map.CollisionCoreCount);
        Assert.Equal([2, 4, 6, 8, 12, 14], map.Cells.Where(c => c.Assignments.Count > 0).Select(c => c.Cpu.IndexInGroup));
        var rerun = Build(OptimizationProfile.Standard, states: result.ExecutionPlan.Entries.ToDictionary(e => e.Target.CanonicalId, e => e.Proposed));
        Assert.False(rerun.ExecutionPlan.HasWork);
    }

    [Fact]
    public void Compact_LabelsExactShareButNeverHidesManualCollision()
    {
        var plan = Build(OptimizationProfile.Compact);
        var preview = CoreMapAnalyzer.BuildFromPlannedDecisions(Cpu, plan);
        Assert.True(preview.Cells[2].CompactShared);
        Assert.Equal(0, preview.CollisionCoreCount);
        var configured = Devices.Select(d => d with
        {
            IrqPolicy = IrqPolicy.SpecifiedProcessors,
            AffinityMask = plan.Decisions.Single(a => a.DeviceInstanceId == d.InstanceId).AffinityMask
        }).ToArray();
        Assert.Equal(1, CoreMapAnalyzer.BuildFromLiveDevices(Cpu, configured).CollisionCoreCount);
        Assert.Equal(1, CoreMapAnalyzer.BuildFromLiveDevices(Cpu, configured, plan).CompactSharedCount);
        configured[0] = configured[0] with { AffinityMask = 4 };
        Assert.Equal(1, CoreMapAnalyzer.BuildFromLiveDevices(Cpu, configured, plan).CollisionCoreCount);
    }

    [Fact]
    public void Standard_RespectsPreservedStorageAffinityEvenOnSmtSibling()
    {
        var storage = Device(DeviceCategory.Storage, 6) with { IrqPolicy = IrqPolicy.SpecifiedProcessors, AffinityMask = 8 };
        var plan = Build(OptimizationProfile.Standard, [.. Devices, storage]);
        Assert.DoesNotContain(plan.Decisions.SelectMany(d => d.AssignedLogicalCpus), i => i is 2 or 3);
        Assert.DoesNotContain(plan.ExecutionPlan.Entries, e => e.Target.DeviceInstanceId == storage.InstanceId);
    }

    [Fact]
    public void Competitive_UsesOneGpuCpuOnlyWhenOneIrqObserved()
    {
        Assert.Single(Build(OptimizationProfile.Competitive).Decisions.Single(d => d.Category == DeviceCategory.Gpu).AssignedLogicalCpus);
        var unknown = Devices[0] with { LiveIrqVectors = [] };
        Assert.Equal(2, Build(OptimizationProfile.Competitive, [unknown]).Decisions.Single().AssignedLogicalCpus.Count);
        Assert.All(Build(OptimizationProfile.Competitive).ExecutionPlan.Entries, e =>
            Assert.True(e.Target.ValueName is "DevicePolicy" or "AssignmentSetOverride" or "DevicePriority"));
    }

    [Fact]
    public void DisplayAudio_RequiresMatchingPciSlotAndVendor()
    {
        Assert.True(WindowsHardwareSystemScanner.IsDisplayAudio(Devices[3], Devices[0]));
        Assert.False(WindowsHardwareSystemScanner.IsDisplayAudio(Devices[3] with { VendorId = 0x8086 }, Devices[0]));
        Assert.False(WindowsHardwareSystemScanner.IsDisplayAudio(Devices[3] with { Location = new(0, 0, 31, 3) }, Devices[0]));
    }

    [Fact]
    public void Evidence_DistinguishesDescriptorsFromSlots()
    {
        var single = new LiveIrqAllocation(true, true, false, [1], 1, "raw");
        Assert.Equal("MSI / MSI-X (PnP)", single.Evidence);
        Assert.Equal("MSI (PnP)", (single with { Vectors = [1, 1] }).Evidence);
        Assert.Equal("MSI-X (PnP)", (single with { Vectors = [1, 2], DescriptorCount = 2 }).Evidence);
        Assert.Equal("IRQ ?", (single with { HasLegacyIntx = true }).Evidence);
    }

    [Fact]
    public void History_VerifiesAllSettingsAndDetectsRebootAndMissingDevices()
    {
        var plan = Build(OptimizationProfile.Standard).ExecutionPlan;
        var store = new InMemoryStateStore();
        var result = new TransactionalApplier(store).Apply(plan);
        var record = Assert.IsType<ChangeRecord>(ChangeRecord.FromResult(plan, result, "boot-2"));
        Assert.Null(ChangeRecord.FromResult(plan, result with { Status = ApplyStatus.NoChangesNeeded }, "boot-2"));
        Assert.Null(ChangeRecord.FromResult(plan, result with { Status = ApplyStatus.RollbackPartialFailure }, "boot-2"));
        Assert.True(ChangeHistory.NeedsRestart(record, "boot-2", DateTimeOffset.UtcNow, TimeSpan.Zero));
        Assert.False(ChangeHistory.NeedsRestart(record, "boot-3", DateTimeOffset.UtcNow, TimeSpan.Zero));
        Assert.Equal((plan.Entries.Count, 0, 0), record.Compare(store.Values));
        store.Values.Remove(plan.Entries[0].Target.CanonicalId);
        store.Values[plan.Entries[1].Target.CanonicalId] = StateValue.Dword(99);
        Assert.Equal((plan.Entries.Count - 2, 1, 1), record.Compare(store.Values));
    }

    [Fact]
    public void RestoreGuard_RejectsClassicMsi32AndOutOfGroupMaskBeforeWrite()
    {
        var limit = new SettingTarget(Devices[0].InstanceId, "K", "MessageNumberLimit");
        var plan = PlanDiffEngine.Compute("test", "Restore", new Dictionary<string, StateValue>(), [new(limit, StateValue.Dword(32), "Test")]);
        Assert.Throws<InvalidDataException>(() => RestoreGuard.Check(plan, Devices, 16));
        RestoreGuard.Check(plan, [Devices[0] with { MsiCapability = MsiCapability.MsiX }], 16);
        var mask = new SettingTarget(Devices[0].InstanceId, "K", "AssignmentSetOverride");
        plan = PlanDiffEngine.Compute("test", "Restore", new Dictionary<string, StateValue>(), [new(mask, StateValue.FromAffinityMask(65536), "Test")]);
        Assert.Throws<InvalidDataException>(() => RestoreGuard.Check(plan, Devices, 16));
    }

    [Fact]
    public void ClassicMsiDropdown_DoesNotOffer32()
    {
        using var theme = new DpiTheme(96);
        using var card = new DeviceCardControl(theme, Devices[0], Cpu.Group0Cpus);
        var list = card.Controls.OfType<ExovanceDropdown>().Single(d => d.Items.Contains("16"));
        Assert.DoesNotContain("32", list.Items);
    }

    [Fact]
    public void RestartDialog_DefaultsToLaterAndClosingIsNotConsent()
    {
        using var theme = new DpiTheme(96);
        using var prompt = new RestartPrompt(theme, UiLanguage.En, 3, null, "");
        Assert.Equal("No, later", prompt.ActiveControl?.Text);
        Assert.NotEqual(DialogResult.Yes, prompt.DialogResult);
        using var view = new DiagnosticsWindow(UiLanguage.Ru, theme.Palette, false, "Report", "Audit", [], "Status");
        Assert.Contains("Диагностика", view.Text);
    }

    [Fact]
    public void ETW_SeparatesKindsRejectsInvalidSamplesAndKeepsPeakCpu()
    {
        var rows = new InterruptAccumulator(2);
        rows.Add("drv.sys", true, 6, 0, 0);
        rows.Add("drv.sys", true, 17, 7, 1);
        rows.Add("drv.sys", false, 1, 4, 1);
        rows.Add("drv.sys", false, double.NaN, 4, 1);
        rows.Add("drv.sys", false, -1, 4, 1);
        rows.Add("drv.sys", false, 40, 4, 2);
        var result = rows.Finish(DateTimeOffset.UtcNow, 3, [0, 25]);
        Assert.Equal(2, result.Rows.Count);
        Assert.Equal(new InterruptSummary("drv.sys", "DPC", 2, 23, 17, 7), result.Rows[0]);
        Assert.Equal(new TraceBucket(25, 1, 17), result.Seconds[1]);
        Assert.Contains("Incomplete", result.Report());
    }

    [Fact]
    public void WindowsCapture_OptInSessionCollectsEventsAndStops()
    {
        if (Environment.GetEnvironmentVariable("EXOVANCE_TEST_ETW") != "1") return;
        var trace = InterruptTrace.Capture(CancellationToken.None);
        Assert.NotEmpty(trace.Rows);
        Assert.Contains(trace.Rows, r => r.Count > 0 && r.PeakUs > 0);
        Assert.Contains(trace.Seconds, b => b.CpuPercent.HasValue);
    }

    [Fact]
    public void Compare_IgnoresTimestampAndFindsSettingsChangedForOneDevice()
    {
        const string report = "=== EXOVANCE DEVICE TWEAKER 0.0.2 ===\nCaptured UTC : 10\n[GPU] A\n  IRQ=1\n[Network] B\n  IRQ=4";
        Assert.Equal("=", ReportComparison.Compare(report, report.Replace("10", "20", StringComparison.Ordinal)));
        string diff = ReportComparison.Compare(report, report.Replace("IRQ=4", "IRQ=2", StringComparison.Ordinal));
        Assert.Contains("[Network] B", diff);
        Assert.DoesNotContain("[GPU]", diff);
        Assert.Throws<InvalidDataException>(() => ReportComparison.Compare("Other", report));
    }
}
