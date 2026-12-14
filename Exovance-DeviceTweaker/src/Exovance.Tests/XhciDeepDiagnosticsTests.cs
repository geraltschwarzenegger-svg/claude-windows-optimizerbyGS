using Exovance.Core;
using Exovance.Diagnostics.Xhci;
using Xunit;

namespace Exovance.Tests;

public sealed class XhciDeepDiagnosticsTests
{
    [Fact]
    public void XhciOriginClassifier_FixesArrowLake777D_AndResolves15B6VidCollision()
    {
        // Regression test: Exovance 2.5 misclassified Intel 8086:777D as CPU-Direct
        var arrowPch = XhciOriginClassifier.Classify(0x8086, 0x777D, new PciLocationInfo(0, 0, 20, 0));
        Assert.Equal(XhciControllerOrigin.ChipsetPch, arrowPch.Origin);

        // Regression test: 15B6 must distinguish Intel TB3 vs AMD AM5 CPU-Direct by VID!
        var intelTb = XhciOriginClassifier.Classify(0x8086, 0x15B6, new PciLocationInfo(0, 5, 0, 0));
        var amdAm5 = XhciOriginClassifier.Classify(0x1022, 0x15B6, new PciLocationInfo(0, 14, 0, 3));
        Assert.Equal(XhciControllerOrigin.ThunderboltUsb4, intelTb.Origin);
        Assert.Equal(XhciControllerOrigin.CpuDirect, amdAm5.Origin);

        // Intel Comet Lake PCH (owner reference PC)
        var cometPch = XhciOriginClassifier.Classify(0x8086, 0x06ED, new PciLocationInfo(0, 0, 20, 0));
        Assert.Equal(XhciControllerOrigin.ChipsetPch, cometPch.Origin);

        // Intel TCSS CPU-Direct Bus 0 Dev 13
        var raptorTcss = XhciOriginClassifier.Classify(0x8086, 0xA71E, new PciLocationInfo(0, 0, 13, 0));
        Assert.Equal(XhciControllerOrigin.CpuDirect, raptorTcss.Origin);
    }

    [Fact]
    public void XhciInstanceIdParser_PreservesFullHidInstanceIdWithoutTruncation()
    {
        string rawPath = @"\\?\HID#VID_1532&PID_00B7&MI_00#7&1A2B3C4D&0&0000#{4d1e55b2-f16f-11cf-88cb-001111000030}";
        var pnp = XhciInstanceIdParser.TryDeviceInterfacePathToPnpInstanceId(rawPath);

        Assert.Equal(@"HID\VID_1532&PID_00B7&MI_00\7&1A2B3C4D&0&0000", pnp);
    }

    [Fact]
    public void XhciInstanceIdParser_ParsesIndirectLocalizedWindowsPciLocationStrings()
    {
        var indirect = XhciInstanceIdParser.ParsePciLocationInformation(
            @"@system32\drivers\pci.sys,#65536;PCI bus %1, device %2, function %3;(0,13,0)");
        Assert.Equal(0, indirect.Bus);
        Assert.Equal(13, indirect.Device);
        Assert.Equal(0, indirect.Function);

        var plainRu = XhciInstanceIdParser.ParsePciLocationInformation("PCI-шина 0, устройство 20, функция 0");
        Assert.Equal(0, plainRu.Bus);
        Assert.Equal(20, plainRu.Device);
        Assert.Equal(0, plainRu.Function);
    }

    [Fact]
    public void UsbCompositeDeviceResolver_TurnsGenericCompositeIntoExactMouseKeyboardMicAndCamera()
    {
        // 1. Wireless gaming mouse exposing kbdhid on MI_00 (macros) + mouhid on MI_01
        var mouseRes = UsbCompositeDeviceResolver.Resolve(
            wmiFallbackName: "Составное USB устройство",
            rootBusReportedDesc: "MCHOSE L7 Ultra",
            ioctlProductString: null,
            rootService: "usbccgp",
            descriptorPollingHz: 8000.0,
            descendants:
            [
                new Exovance.Windows.NativeCfgMgrAndUsbApi.DevNodeDescendantInfo(@"HID\VID_373E&PID_001E&MI_00\1", null, "Клавиатура HID", null, "Keyboard", "kbdhid"),
                new Exovance.Windows.NativeCfgMgrAndUsbApi.DevNodeDescendantInfo(@"HID\VID_373E&PID_001E&MI_01\2", null, "HID-совместимая мышь", null, "Mouse", "mouhid")
            ]);
        Assert.Equal("MCHOSE L7 Ultra", mouseRes.DisplayName);
        Assert.Equal(UsbDeviceRole.Mouse, mouseRes.Role);

        // 2. USB Microphone with AudioEndpoint + MI_03 HID mute button -> Microphone wins over HID!
        var micRes = UsbCompositeDeviceResolver.Resolve(
            wmiFallbackName: "Составное USB устройство",
            rootBusReportedDesc: null,
            ioctlProductString: null,
            rootService: "usbccgp",
            descriptorPollingHz: null,
            descendants:
            [
                new Exovance.Windows.NativeCfgMgrAndUsbApi.DevNodeDescendantInfo(@"SWD\MMDEVAPI\{0.0.1.00000000}.{GUID}", null, "Микрофон (2- Fifine K669B Microphone)", null, "AudioEndpoint", null),
                new Exovance.Windows.NativeCfgMgrAndUsbApi.DevNodeDescendantInfo(@"HID\VID_3142&PID_0001&MI_03\1", null, "Устройство ввода USB", null, "HIDClass", "HidUsb")
            ]);
        Assert.Equal("Fifine K669B Microphone", micRes.DisplayName);
        Assert.Equal(UsbDeviceRole.Microphone, micRes.Role);

        // 3. Laptop composite camera (5986:217B) -> resolves real BusReported camera name & Camera role!
        var camRes = UsbCompositeDeviceResolver.Resolve(
            wmiFallbackName: "Составное USB устройство",
            rootBusReportedDesc: "Integrated Camera",
            ioctlProductString: null,
            rootService: "usbccgp",
            descriptorPollingHz: null,
            descendants:
            [
                new Exovance.Windows.NativeCfgMgrAndUsbApi.DevNodeDescendantInfo(@"USB\VID_5986&PID_217B&MI_00\1", "Integrated Camera", "Integrated Camera", null, "Camera", "usbvideo")
            ]);
        Assert.Equal("Integrated Camera", camRes.DisplayName);
        Assert.Equal(UsbDeviceRole.Camera, camRes.Role);
    }

    [Fact]
    public void XhciDiagnosticsAnalyzer_DetectsContentionUnusedCpuDirectDowngradeAndCore0()
    {
        var mouseEndpoint = new UsbEndpointNode(
            1, HubDepth: 1, "Razer Viper V4 Pro 8K Dongle", "Razer", 0x1532, 0x00C0,
            @"USB\VID_1532&PID_00C0\123", UsbDeviceRole.GamingDongle,
            UsbNegotiatedSpeed.FullSpeed12Mbps, UsbNegotiatedSpeed.HighSpeed480Mbps,
            IsSpeedDowngraded: true, IsHub: false, IsComposite: true,
            LivePollingHz: 4000.0, PowerSavingSupportState.Enabled, Array.Empty<UsbEndpointNode>());

        var micEndpoint = new UsbEndpointNode(
            2, HubDepth: 0, "Fifine USB Microphone", "Fifine", 0x3142, 0x0001,
            @"USB\VID_3142&PID_0001\456", UsbDeviceRole.Microphone,
            UsbNegotiatedSpeed.FullSpeed12Mbps, UsbNegotiatedSpeed.FullSpeed12Mbps,
            IsSpeedDowngraded: false, IsHub: false, IsComposite: true,
            LivePollingHz: null, PowerSavingSupportState.Disabled, Array.Empty<UsbEndpointNode>());

        var chipsetCtrl = new XhciControllerSnapshot(
            @"PCI\VEN_1022&DEV_43F7\4&111&0&0008", "AMD Chipset xHCI", 0x1022, 0x43F7, 0,
            new PciLocationInfo(0, 6, 0, 0), "USBXHCI.SYS", "10.0", XhciControllerOrigin.ChipsetPch, "AMD 600 PCH",
            UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, MsiCapability.MsiX, MsiEnabled: false, null, 8, true,
            Array.Empty<int>(), 0, AffinityMask: 0x1UL, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal,
            PowerSavingSupportState.Enabled, true, "", 10, [mouseEndpoint, micEndpoint], 4000.0, IsUnused: false,
            Array.Empty<XhciDiagnosticFinding>());

        var unusedCpuCtrl = new XhciControllerSnapshot(
            @"PCI\VEN_1022&DEV_15B6\4&222&0&0041", "AMD CPU-Direct xHCI", 0x1022, 0x15B6, 0,
            new PciLocationInfo(0, 14, 0, 3), "USBXHCI.SYS", "10.0", XhciControllerOrigin.CpuDirect, "AMD AM5 CPU",
            UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, MsiCapability.MsiX, MsiEnabled: true, null, 8, true,
            Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal,
            PowerSavingSupportState.Disabled, false, "", 4, Array.Empty<UsbEndpointNode>(), null, IsUnused: true,
            Array.Empty<XhciDiagnosticFinding>());

        var (enriched, global) = XhciDiagnosticsAnalyzer.Analyze([chipsetCtrl, unusedCpuCtrl]);

        var codes = enriched[0].Findings.Select(f => f.Code).ToHashSet();
        Assert.Contains("XHCI_SHARED_CONTENTION", codes);
        Assert.Contains("XHCI_UNUSED_CPU_DIRECT_AVAILABLE", codes);
        Assert.Contains("XHCI_SPEED_DOWNGRADE", codes);
        Assert.Contains("XHCI_HUB_HOP_LATENCY", codes);
        Assert.Contains("XHCI_MSI_DISABLED", codes);
        Assert.Contains("XHCI_CORE0_PINNED", codes);
        Assert.Contains("XHCI_POWER_SAVING_ENABLED", codes);
        Assert.Contains("Pure user-mode", enriched[0].ImodUserModeStatus);
        Assert.Contains(global, g => g.Code == "XHCI_UNUSED_CPU_DIRECT_AVAILABLE");
    }
}
