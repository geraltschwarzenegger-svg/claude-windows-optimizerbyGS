using Exovance.Core;
using Exovance.Diagnostics;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Irq;
using Exovance.Optimization;
using Exovance.UI;
using Xunit;

namespace Exovance.Tests;

[Collection("WinFormsGui")]
public sealed class LiveIrqManualResetAndUiTests
{
    [Fact]
    public void LiveIrqResourceParser_DistinguishesMsiVectorsFromLegacyIntx()
    {
        // Build a synthetic CM_RESOURCE_LIST with 1 list and 2 partial descriptors (1 MSI 4-message + 1 INTx line 16)
        var blob = new byte[4 + 16 + 20 + 20];
        BitConverter.GetBytes(1u).CopyTo(blob, 0);   // List Count = 1
        BitConverter.GetBytes(2u).CopyTo(blob, 4 + 12); // Partial Count = 2

        // Descriptor 0: Interrupt (Type=2), Message flag (0x0002), MessageCount=4, BaseVector=-20
        int d0 = 20;
        blob[d0] = 2;
        BitConverter.GetBytes((ushort)0x0002).CopyTo(blob, d0 + 2);
        BitConverter.GetBytes((ushort)4).CopyTo(blob, d0 + 6);
        BitConverter.GetBytes(-20).CopyTo(blob, d0 + 8);

        // Descriptor 1: Interrupt (Type=2), Legacy INTx (flags=0), Vector=16
        int d1 = 40;
        blob[d1] = 2;
        BitConverter.GetBytes((ushort)0x0000).CopyTo(blob, d1 + 2);
        BitConverter.GetBytes(16).CopyTo(blob, d1 + 8);

        var parsed = LiveIrqResourceParser.ParseCmResourceList(blob);
        Assert.True(parsed.IsStarted);
        Assert.True(parsed.HasMsiVectors);
        Assert.True(parsed.HasLegacyIntx);
        Assert.Equal(2, parsed.DescriptorCount);
        Assert.Equal(5, parsed.Vectors.Count); // 4 MSI vectors + 1 INTx
        Assert.Contains(-20, parsed.Vectors);
        Assert.Contains(16, parsed.Vectors);
    }

    [Fact]
    public void ManualEditPlanBuilder_BlocksVirtualAndMsiOnlyDisable_AndClearsMaskOnMachineDefault()
    {
        var xhci = new PciDeviceSnapshot(
            @"PCI\VEN_8086&DEV_06ED\3&11583659&0&A0", "Intel xHCI", DeviceCategory.UsbXhci, GpuClass.Unknown,
            0x8086, 0x06ED, new PciLocationInfo(0, 0, 20, 0), MsiCapability.MsiX, true, 8, 8, SupportsIntx: false,
            Array.Empty<int>(), 0, 0x4UL, IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Disabled);

        // 1. Disabling MSI on MSI-only device must fail validation
        var bad = ManualEditPlanBuilder.BuildPlan("s1", 16,
            [new ManualDeviceEdit(xhci, EnableMsi: false, null, IrqPolicy.MachineDefault, IrqPriority.Normal, null)],
            new Dictionary<string, StateValue>());
        Assert.False(bad.IsValid);
        Assert.Contains(bad.ValidationErrors, e => e.Contains("MSI-only", StringComparison.OrdinalIgnoreCase));

        // 2. Switching to MachineDefault must explicitly delete AssignmentSetOverride (StateValue.Absent)
        var affKey = $@"SYSTEM\CurrentControlSet\Enum\{xhci.InstanceId}\Device Parameters\Interrupt Management\Affinity Policy";
        var maskTarget = new SettingTarget(xhci.InstanceId, affKey, "AssignmentSetOverride");
        var current = new Dictionary<string, StateValue> { [maskTarget.CanonicalId] = StateValue.FromAffinityMask(0x4UL) };

        var good = ManualEditPlanBuilder.BuildPlan("s2", 16,
            [new ManualDeviceEdit(xhci, EnableMsi: true, null, IrqPolicy.MachineDefault, IrqPriority.Normal, null)],
            current);
        Assert.True(good.IsValid);
        Assert.NotNull(good.Plan);
        var maskEntry = good.Plan!.Entries.Single(e => e.Target.ValueName == "AssignmentSetOverride");
        Assert.Equal(PlanChangeKind.Delete, maskEntry.Kind);
        Assert.Equal(StateValue.Absent(), maskEntry.Proposed);
    }

    [Fact]
    public void ResetToDefaultsPlanner_NeverDisablesMsiAndSkipsVirtualDevices()
    {
        var phys = new PciDeviceSnapshot(
            @"PCI\VEN_10DE&DEV_2882\4&1&0&0008", "RTX 4060", DeviceCategory.Gpu, GpuClass.Discrete,
            0x10DE, 0x2882, new PciLocationInfo(0, 1, 0, 0), MsiCapability.MsiX, true, 8, 16, true,
            Array.Empty<int>(), 0, 0x5000UL, IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Unsupported);

        var virt = new PciDeviceSnapshot(
            @"SWD\WINTUN\{9}", "WireGuard Tunnel", DeviceCategory.Network, GpuClass.Unknown,
            0, 0, new PciLocationInfo(0, -1, -1, -1), MsiCapability.None, false, null, null, true,
            Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined, PowerSavingSupportState.Unsupported,
            NetworkDetails: new NetworkAdapterSnapshot(@"SWD\WINTUN\{9}", "{9}", "WireGuard", "wintun.sys", "0.14",
                NetworkDriverModel.Virtual, "Virtual", true, "WINTUN", false,
                new RssState(null, null, null, null, null, null), null, false, Array.Empty<string>(), PowerSavingSupportState.Unsupported,
                MsiCapability.None, false, null, null, true, 0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined));

        var plan = ResetToDefaultsPlanner.BuildResetPlan("snap-rst", [phys, virt], new Dictionary<string, StateValue>());

        Assert.DoesNotContain(plan.Entries, e => e.Target.DeviceInstanceId.Contains("WINTUN", StringComparison.OrdinalIgnoreCase));
        Assert.DoesNotContain(plan.Entries, e => e.Target.ValueName.Equals("MSISupported", StringComparison.OrdinalIgnoreCase));
        Assert.Contains(plan.Entries, e => e.Target.ValueName == "AssignmentSetOverride" && e.Proposed == StateValue.Absent());
    }

    [Fact]
    public void RedactedDiagnosticsExporter_StripsUsernamesAndLongUsbSerials()
    {
        string raw = @"Path C:\Users\SecretPlayer\Desktop\log.txt and device USB\VID_1532&PID_00C0\ABCD1234567890XYZ";
        string redacted = RedactedDiagnosticsExporter.RedactSensitiveTokens(raw);

        Assert.DoesNotContain("SecretPlayer", redacted, StringComparison.Ordinal);
        Assert.DoesNotContain("ABCD1234567890XYZ", redacted, StringComparison.Ordinal);
        Assert.Contains(@"\Users\<REDACTED>", redacted, StringComparison.Ordinal);
        Assert.Contains("<SERIAL_REDACTED>", redacted, StringComparison.Ordinal);
    }

    [Fact]
    public void DeviceCardAndXhciCardAndPlanDiffDialog_ConstructScaleAndDisposeCleanly()
    {
        var raw = Enumerable.Range(0, 16)
            .Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, 0, 16L * 1024 * 1024, 0))
            .ToList();
        var cpu = CpuTopologyBuilder.Build(CpuVendor.Intel, "Synthetic 8C/16T", raw, null, "Synthetic");

        var xhci = new XhciControllerSnapshot(
            @"PCI\VEN_8086&DEV_06ED\3&11583659&0&A0", "Intel Comet Lake xHCI", 0x8086, 0x06ED, 0,
            new PciLocationInfo(0, 0, 20, 0), "USBXHCI.SYS", "10.0", XhciControllerOrigin.ChipsetPch, "PCH",
            UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, MsiCapability.MsiX, true, null, 8, true,
            [-20], 0, 0x4UL, IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Disabled, false,
            "Pure user-mode", 8, Array.Empty<UsbEndpointNode>(), 4000.0, false, Array.Empty<XhciDiagnosticFinding>());

        var dev = new PciDeviceSnapshot(
            xhci.InstanceId, xhci.FriendlyName, DeviceCategory.UsbXhci, GpuClass.Unknown,
            0x8086, 0x06ED, xhci.Location, xhci.MsiCapability, true, null, 8, true, [-20], 0, 0x4UL,
            IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Disabled, XhciDetails: xhci);

        using var theme96 = new DpiTheme(96);
        using var theme192 = new DpiTheme(192);

        using var devCard = new DeviceCardControl(theme96, dev, cpu.Group0Cpus);
        devCard.Width = 900;
        devCard.UpdateTheme(theme192);
        Assert.False(devCard.HasPendingChanges);
        Assert.False(devCard.IsReadOnly);

        using var xhciCard = new XhciVisualCardControl(theme96, xhci);
        xhciCard.Width = 900;
        xhciCard.UpdateTheme(theme192);
        Assert.True(xhciCard.Height > 0);

        var plan = PlanDiffEngine.Compute("s-ui", "Standard", new Dictionary<string, StateValue>(), Array.Empty<PlanIntent>());
        using var dlg = new PlanDiffPreviewDialog(plan, new InMemoryStateStore(), isElevated: false, "Synthetic CPU");
        Assert.Equal("Exovance PlanDiff Preview — Standard", dlg.Text);
    }
}
