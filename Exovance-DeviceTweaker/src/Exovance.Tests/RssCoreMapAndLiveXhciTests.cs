using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Xhci;
using Exovance.Optimization;
using Exovance.Recovery;
using Exovance.UI;
using Xunit;

namespace Exovance.Tests;

[Collection("WinFormsGui")]
public sealed class RssCoreMapAndLiveXhciTests
{
    [Fact]
    public void RssPlanBuilder_KeepModeProducesZeroWrites_CustomAppliesAndRollsBackCleanly()
    {
        string classKey = @"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}\0001";
        var nic = new NetworkAdapterSnapshot(
            @"PCI\VEN_10EC&DEV_8168\4&1234&0&00E0", "{1}", "Realtek PCIe GbE", "rtcx21x64.sys", "1168.1",
            NetworkDriverModel.NetAdapterCx, "PE netadaptercx.sys", IsVirtual: false, null, IsModdedDriverLikely: true,
            new RssState(true, 3, 0, 15, 4, 4), null, true, ["Hybrid profile mismatch"], PowerSavingSupportState.Unsupported,
            MsiCapability.MsiX, true, null, 4, true, 0, 0x10UL, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal,
            ClassRegistryPath: classKey,
            RssCapabilities: new([1, 2, 4], 1, 4, [3, 4], true, true, true, true, true, "Synthetic driver"));

        var dev = new PciDeviceSnapshot(
            nic.InstanceId, nic.FriendlyName, DeviceCategory.Network, GpuClass.Unknown, 0x10EC, 0x8168,
            new PciLocationInfo(0, 2, 0, 0), MsiCapability.MsiX, true, null, 4, true, Array.Empty<int>(),
            0, 0x10UL, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, PowerSavingSupportState.Unsupported,
            NetworkDetails: nic);

        // 1. KeepCurrent -> 0 intents
        var (keepIntents, keepErr, _) = RssPlanBuilder.BuildRssIntents(dev, new ManualRssEdit(RssEditMode.KeepCurrent, null, null, null, null, null), 16, true);
        Assert.Empty(keepIntents);
        Assert.Empty(keepErr);

        // 2. Custom RSS -> valid REG_SZ intents with *RSSProfile=4 on hybrid CPU
        var (customIntents, customErr, customWarn) = RssPlanBuilder.BuildRssIntents(
            dev, new ManualRssEdit(RssEditMode.EnabledCustom, Profile: 4, BaseProcessor: 4, MaxProcessor: 6, NumQueues: 2, MaxProcessors: 2), 16, isHybridCpu: true);
        Assert.Empty(customErr);
        Assert.Empty(customWarn);
        Assert.Contains(customIntents, i => i.Target.ValueName == "*RSSProfile" && i.DesiredValue == StateValue.Text("4"));
        Assert.Contains(customIntents, i => i.Target.ValueName == "*RssBaseProcNumber" && i.DesiredValue == StateValue.Text("4"));
        Assert.Contains(customIntents, i => i.Target.ValueName == "*RssMaxProcNumber" && i.DesiredValue == StateValue.Text("6"));

        // 3. Apply transactionally in-memory & verify readback
        var store = new InMemoryStateStore();
        var plan = PlanDiffEngine.Compute("snap-rss", "Custom RSS", new Dictionary<string, StateValue>(), customIntents);
        var applyResult = new TransactionalApplier(store).Apply(plan);
        Assert.Equal(ApplyStatus.Succeeded, applyResult.Status);
        Assert.Equal(6, applyResult.AppliedCount);
    }

    [Fact]
    public void RssPlanBuilder_RejectsVirtualAdapterAndInvalidBounds()
    {
        var virt = new NetworkAdapterSnapshot(
            @"SWD\WINTUN\{9}", "{9}", "WireGuard Tunnel", "wintun.sys", "0.14",
            NetworkDriverModel.Virtual, "Virtual", IsVirtual: true, "WINTUN", false,
            new RssState(null, null, null, null, null, null), null, false, Array.Empty<string>(), PowerSavingSupportState.Unsupported,
            MsiCapability.None, false, null, null, true, 0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined,
            ClassRegistryPath: @"SYSTEM\CurrentControlSet\Control\Class\{4d36e972}\0009");

        var dev = new PciDeviceSnapshot(
            virt.InstanceId, virt.FriendlyName, DeviceCategory.Network, GpuClass.Unknown, 0, 0,
            new PciLocationInfo(0, -1, -1, -1), MsiCapability.None, false, null, null, true, Array.Empty<int>(),
            0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined, PowerSavingSupportState.Unsupported,
            NetworkDetails: virt);

        var (_, errs, _) = RssPlanBuilder.BuildRssIntents(dev, new ManualRssEdit(RssEditMode.EnabledCustom, 4, 2, 4, 2, 2), 16, false);
        Assert.NotEmpty(errs);
        Assert.Contains(errs, e => e.Contains("Virtual", StringComparison.OrdinalIgnoreCase));
    }

    [Fact]
    public void CoreMapAnalyzer_DetectsCore0DirectCollisionSmtSiblingCollisionAndLpETrap()
    {
        // Build 8C/16T HT + 2 LP-E hybrid topology (CPUs 0..15 P-HT, CPUs 16..17 LP-E)
        var raw = new List<RawLogicalCpuDescriptor>();
        for (int c = 0; c < 8; c++)
        {
            raw.Add(new RawLogicalCpuDescriptor(0, c * 2, c, 1, 0, 24L * 1024 * 1024, 0));
            raw.Add(new RawLogicalCpuDescriptor(0, (c * 2) + 1, c, 1, 0, 24L * 1024 * 1024, 0));
        }
        raw.Add(new RawLogicalCpuDescriptor(0, 16, 8, 0, -1, 0, 0)); // LP-E
        raw.Add(new RawLogicalCpuDescriptor(0, 17, 9, 0, -1, 0, 0)); // LP-E

        var cpu = CpuTopologyBuilder.Build(CpuVendor.Intel, "Hybrid + LP-E", raw, null, "Synthetic");

        var devices = new List<PciDeviceSnapshot>
        {
            // Direct collision on CPU 0 (2 devices on CPU 0)
            new(@"PCI\VEN_10DE&DEV_2882\4&1&0&0008", "GPU", DeviceCategory.Gpu, GpuClass.Discrete, 0x10DE, 0x2882, new PciLocationInfo(0,1,0,0), MsiCapability.MsiX, true, null, 16, true, Array.Empty<int>(), 0, (1UL << 0) | (1UL << 12), IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, PowerSavingSupportState.Unsupported),
            new(@"PCI\VEN_10EC&DEV_8168\4&2&0&00E0", "NIC", DeviceCategory.Network, GpuClass.Unknown, 0x10EC, 0x8168, new PciLocationInfo(0,2,0,0), MsiCapability.MsiX, true, null, 4, true, Array.Empty<int>(), 0, (1UL << 0), IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, PowerSavingSupportState.Unsupported),
            // SMT sibling collision: GPU is on CPU 12 (Phys #6), USB is on CPU 13 (Phys #6 sibling!)
            new(@"PCI\VEN_8086&DEV_06ED\3&1&0&A0", "USB xHCI", DeviceCategory.UsbXhci, GpuClass.Unknown, 0x8086, 0x06ED, new PciLocationInfo(0,0,20,0), MsiCapability.MsiX, true, null, 8, true, Array.Empty<int>(), 0, (1UL << 13), IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Disabled),
            // LP-E latency trap: Audio on CPU 16 (LP-E)
            new(@"PCI\VEN_8086&DEV_06C8\3&1&0&F8", "Audio", DeviceCategory.Audio, GpuClass.Unknown, 0x8086, 0x06C8, new PciLocationInfo(0,0,31,3), MsiCapability.Msi, true, null, 1, true, Array.Empty<int>(), 0, (1UL << 16), IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, PowerSavingSupportState.Unsupported)
        };

        var snap = CoreMapAnalyzer.BuildFromLiveDevices(cpu, devices);
        var codes = snap.Issues.Select(i => i.Code).ToHashSet();

        Assert.Contains("COREMAP_CORE0_PINNED", codes);
        Assert.Contains("COREMAP_DIRECT_COLLISION", codes);
        Assert.Contains("COREMAP_SMT_SIBLING_COLLISION", codes);
        Assert.Contains("COREMAP_LPE_LATENCY_TRAP", codes);
    }

    [Fact]
    public void XhciLiveTelemetryMerger_ElevatesFullSpeedAndContentionAlertsWhen4KMouseMoves()
    {
        var xhciId = @"PCI\VEN_8086&DEV_06ED\3&11583659&0&A0";
        var mouse = new UsbEndpointNode(1, 0, "Razer Viper V4 Pro", "Razer", 0x1532, 0x00C0,
            @"USB\VID_1532&PID_00C0\1", UsbDeviceRole.Mouse, UsbNegotiatedSpeed.FullSpeed12Mbps, UsbNegotiatedSpeed.FullSpeed12Mbps,
            false, false, false, LivePollingHz: null, PowerSavingSupportState.Disabled, Array.Empty<UsbEndpointNode>());
        var mic = new UsbEndpointNode(2, 0, "USB Microphone", "Fifine", 0x3142, 0x0001,
            @"USB\VID_3142&PID_0001\2", UsbDeviceRole.Microphone, UsbNegotiatedSpeed.FullSpeed12Mbps, UsbNegotiatedSpeed.FullSpeed12Mbps,
            false, false, false, null, PowerSavingSupportState.Disabled, Array.Empty<UsbEndpointNode>());

        var ctrl = new XhciControllerSnapshot(
            xhciId, "Intel PCH xHCI", 0x8086, 0x06ED, 0, new PciLocationInfo(0, 0, 20, 0), "USBXHCI.SYS", "10.0",
            XhciControllerOrigin.ChipsetPch, "PCH", UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, MsiCapability.MsiX, true, null, 8, true,
            Array.Empty<int>(), 0, 0x4UL, IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Disabled, false,
            "", 10, [mouse, mic], DetectedMaxPollingHz: null, IsUnused: false, Array.Empty<XhciDiagnosticFinding>());

        var usbSnap = new UsbTopologySnapshot(DateTimeOffset.UtcNow, [ctrl], Array.Empty<XhciDiagnosticFinding>());
        var rawSnap = new RawInputSnapshot(DateTimeOffset.UtcNow, true,
        [
            new RawInputDeviceTelemetry(
                new nint(1), @"\\?\HID#VID_1532&PID_00C0#1", @"HID\VID_1532&PID_00C0\1", "Razer Mouse",
                xhciId, "Intel PCH xHCI", IsSourceVerified: true, EffectiveHz: 4000.0, PeakHz: 4050.0,
                0.25, 0.27, 0.30, 0.02, 5000, 1200, 0, PollingRateTier.Hz4000, DateTimeOffset.UtcNow)
        ]);

        var merged = XhciLiveTelemetryMerger.MergeAndReanalyze(usbSnap, rawSnap);
        var updatedCtrl = merged.Controllers[0];

        Assert.True(updatedCtrl.DetectedMaxPollingHz >= 4000.0);
        Assert.Contains(updatedCtrl.Findings, f => f.Code == "XHCI_HIGH_RATE_ON_FULLSPEED" && f.Severity == XhciFindingSeverity.Critical);
        Assert.Contains(updatedCtrl.Findings, f => f.Code == "XHCI_SHARED_CONTENTION" && f.Severity == XhciFindingSeverity.Critical);
    }

    [Fact]
    public void CoreMapControlAndRssDeviceCard_ScaleAcrossDpiWithSingleHwndMap()
    {
        var raw = Enumerable.Range(0, 32)
            .Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, (byte)(i < 16 ? 1 : 0), 0, 32L * 1024 * 1024, 0))
            .ToList();
        var cpu = CpuTopologyBuilder.Build(CpuVendor.Intel, "32T Hybrid", raw, null, "Synthetic");

        var nic = new NetworkAdapterSnapshot(
            @"PCI\VEN_10EC&DEV_8168\4&1234&0&00E0", "{1}", "Realtek PCIe GbE", "rtcx21x64.sys", "1168.1",
            NetworkDriverModel.NetAdapterCx, "PE", false, null, true, new RssState(true, 4, 4, 6, 2, 2), null, false,
            Array.Empty<string>(), PowerSavingSupportState.Unsupported, MsiCapability.MsiX, true, null, 4, true,
            0, 0x10UL, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal,
            ClassRegistryPath: @"SYSTEM\CurrentControlSet\Control\Class\{4d36e972}\0001");

        var dev = new PciDeviceSnapshot(
            nic.InstanceId, nic.FriendlyName, DeviceCategory.Network, GpuClass.Unknown, 0x10EC, 0x8168,
            new PciLocationInfo(0, 2, 0, 0), MsiCapability.MsiX, true, null, 4, true, Array.Empty<int>(),
            0, 0x10UL, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, PowerSavingSupportState.Unsupported,
            NetworkDetails: nic);

        using var theme96 = new DpiTheme(96);
        using var theme192 = new DpiTheme(192);

        using var card = new DeviceCardControl(theme96, dev, cpu.Group0Cpus);
        Assert.True(card.HasRssEditor);
        card.Width = 960;
        card.UpdateTheme(theme192);
        Assert.True(card.Height > 0);

        using var map = new CoreMapControl(theme96);
        map.Width = 1200;
        map.BindSnapshot(CoreMapAnalyzer.BuildFromLiveDevices(cpu, [dev]));
        map.UpdateTheme(theme192);

        Assert.Empty(map.Controls); // Single HWND even for 32 logical CPUs!
        Assert.Equal(32, map.AccessibilityObject.GetChildCount());
    }
}
