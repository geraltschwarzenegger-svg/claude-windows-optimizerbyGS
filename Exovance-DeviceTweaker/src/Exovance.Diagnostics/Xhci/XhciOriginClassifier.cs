using Exovance.Core;

namespace Exovance.Diagnostics.Xhci;

public sealed record XhciOriginClassification(
    XhciControllerOrigin Origin,
    UsbNegotiatedSpeed TypicalMaxSpeed,
    string Evidence);

public static class XhciOriginClassifier
{
    private const ushort VendorIntel = 0x8086;
    private const ushort VendorAmd = 0x1022;
    private const ushort VendorAsmedia = 0x1B21;
    private const ushort VendorRenesas = 0x1912;
    private const ushort VendorVia = 0x1106;
    private const ushort VendorFresco = 0x1B73;
    private const ushort VendorNvidia = 0x10DE;
    private const ushort VendorVmware = 0x15AD;
    private const ushort VendorQemu = 0x1B36;
    private const ushort VendorMicrosoft = 0x1414;

    private static readonly Dictionary<(ushort Vid, ushort Did), XhciOriginClassification> KnownControllers = new()
    {
        // --- Intel PCH / Chipset xHCI (Bus 0 Dev 20) ---
        [(0x8086, 0xA12F)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeed5Gbps, "Intel 100-Series PCH xHCI (8086:A12F)"),
        [(0x8086, 0xA2AF)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeed5Gbps, "Intel 200-Series PCH xHCI (8086:A2AF)"),
        [(0x8086, 0xA36D)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel 300-Series PCH xHCI (8086:A36D)"),
        [(0x8086, 0x06ED)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Comet Lake 400-Series PCH xHCI (8086:06ED)"),
        [(0x8086, 0x43ED)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel Rocket Lake 500-Series PCH xHCI (8086:43ED)"),
        [(0x8086, 0x51ED)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Alder/Raptor Lake-P PCH xHCI (8086:51ED)"),
        [(0x8086, 0x7AE0)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel 600-Series PCH xHCI (8086:7AE0)"),
        [(0x8086, 0x7A60)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel 700-Series PCH xHCI (8086:7A60)"),
        [(0x8086, 0x7E7D)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel Meteor Lake SoC PCH xHCI (8086:7E7D)"),
        // Explicit fix for Exovance 2.5 bug: 8086:777D is Arrow Lake 800-Series PCH Chipset xHCI, NOT CPU-Direct!
        [(0x8086, 0x777D)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel Arrow Lake 800-Series PCH Chipset xHCI (8086:777D)"),
        [(0x8086, 0xA87D)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel Lunar Lake PCH xHCI (8086:A87D)"),

        // --- Intel CPU-Integrated TCSS / Thunderbolt / USB4 xHCI (Bus 0 Dev 13) ---
        [(0x8086, 0x9A13)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Tiger Lake CPU-Direct TCSS xHCI (8086:9A13)"),
        [(0x8086, 0x461E)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Alder Lake CPU-Direct TCSS xHCI (8086:461E)"),
        [(0x8086, 0xA71E)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Raptor Lake CPU-Direct TCSS xHCI (8086:A71E)"),
        [(0x8086, 0x7EC0)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel Meteor Lake CPU-Direct TCSS xHCI (8086:7EC0)"),
        [(0x8086, 0x777E)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel Arrow Lake CPU-Direct TCSS xHCI (8086:777E)"),

        // --- Intel Discrete Thunderbolt Controllers (Explicit VID=8086 avoids AMD AM5 15B6 collision!) ---
        [(0x8086, 0x15B5)] = new(XhciControllerOrigin.ThunderboltUsb4, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Alpine Ridge Thunderbolt 3 xHCI (8086:15B5)"),
        [(0x8086, 0x15B6)] = new(XhciControllerOrigin.ThunderboltUsb4, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Alpine Ridge Thunderbolt 3 xHCI (8086:15B6)"),
        [(0x8086, 0x15D4)] = new(XhciControllerOrigin.ThunderboltUsb4, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Alpine Ridge 4C Thunderbolt 3 xHCI (8086:15D4)"),
        [(0x8086, 0x15EC)] = new(XhciControllerOrigin.ThunderboltUsb4, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Titan Ridge Thunderbolt 3 xHCI (8086:15EC)"),
        [(0x8086, 0x15F0)] = new(XhciControllerOrigin.ThunderboltUsb4, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Titan Ridge 4C Thunderbolt 3 xHCI (8086:15F0)"),
        [(0x8086, 0x1138)] = new(XhciControllerOrigin.ThunderboltUsb4, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "Intel Maple Ridge Thunderbolt 4 xHCI (8086:1138)"),
        [(0x8086, 0x5786)] = new(XhciControllerOrigin.ThunderboltUsb4, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "Intel Barlow Ridge Thunderbolt 5 xHCI (8086:5786)"),

        // --- AMD CPU-Direct xHCI (AM4 / AM5 / Mobile APU) ---
        [(0x1022, 0x145C)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeed5Gbps, "AMD Ryzen Zen/Zen+ CPU-Direct xHCI (1022:145C)"),
        [(0x1022, 0x148C)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen Zen 2 (Matisse) CPU-Direct xHCI (1022:148C)"),
        [(0x1022, 0x149C)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen Zen 3 (Vermeer) CPU-Direct xHCI (1022:149C)"),
        [(0x1022, 0x15B6)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen AM5 (Raphael/Granite Ridge) CPU-Direct xHCI #0 (1022:15B6)"),
        [(0x1022, 0x15B7)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen AM5 (Raphael/Granite Ridge) CPU-Direct xHCI #1 (1022:15B7)"),
        [(0x1022, 0x15B8)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen AM5 CPU-Direct xHCI #2 (1022:15B8)"),
        [(0x1022, 0x15D4)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen APU CPU-Direct xHCI (1022:15D4)"),
        [(0x1022, 0x1619)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen Mobile CPU-Direct xHCI (1022:1619)"),
        [(0x1022, 0x162C)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen Mobile CPU-Direct xHCI (1022:162C)"),
        [(0x1022, 0x1639)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen 5000G/Mobile CPU-Direct xHCI (1022:1639)"),
        [(0x1022, 0x1668)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen 7040/8040 CPU-Direct xHCI (1022:1668)"),
        [(0x1022, 0x1669)] = new(XhciControllerOrigin.CpuDirect, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD Ryzen 7040/8040 USB4/CPU-Direct xHCI (1022:1669)"),

        // --- AMD Chipset (Promontory / B550 / X570 / B650 / X670 / X870) ---
        [(0x1022, 0x43BB)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD 300/400-Series Chipset xHCI (1022:43BB)"),
        [(0x1022, 0x43D5)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD 400-Series Chipset xHCI (1022:43D5)"),
        [(0x1022, 0x43EE)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "AMD 500-Series (B550/A520) Chipset xHCI (1022:43EE)"),
        [(0x1022, 0x43F7)] = new(XhciControllerOrigin.ChipsetPch, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "AMD 600/800-Series (Prom21) Chipset xHCI (1022:43F7)"),

        // --- Discrete / Add-In / USB4 Controllers ---
        [(0x1B21, 0x1142)] = new(XhciControllerOrigin.DiscreteAddIn, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "ASMedia ASM1142 PCIe xHCI (1B21:1142)"),
        [(0x1B21, 0x2142)] = new(XhciControllerOrigin.DiscreteAddIn, UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, "ASMedia ASM2142 PCIe xHCI (1B21:2142)"),
        [(0x1B21, 0x3242)] = new(XhciControllerOrigin.DiscreteAddIn, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "ASMedia ASM3242 USB 3.2 Gen 2x2 PCIe xHCI (1B21:3242)"),
        [(0x1B21, 0x2425)] = new(XhciControllerOrigin.ThunderboltUsb4, UsbNegotiatedSpeed.SuperSpeedPlus20Gbps, "ASMedia ASM4242 USB4 xHCI (1B21:2425)"),
        [(0x1912, 0x0014)] = new(XhciControllerOrigin.DiscreteAddIn, UsbNegotiatedSpeed.SuperSpeed5Gbps, "Renesas uPD720201 PCIe xHCI (1912:0014)"),
        [(0x1912, 0x0015)] = new(XhciControllerOrigin.DiscreteAddIn, UsbNegotiatedSpeed.SuperSpeed5Gbps, "Renesas uPD720202 PCIe xHCI (1912:0015)"),
        [(0x1106, 0x3483)] = new(XhciControllerOrigin.DiscreteAddIn, UsbNegotiatedSpeed.SuperSpeed5Gbps, "VIA VL805 PCIe xHCI (1106:3483)")
    };

    public static XhciOriginClassification Classify(
        ushort vendorId,
        ushort deviceId,
        PciLocationInfo? location,
        string? friendlyName = null)
    {
        if (KnownControllers.TryGetValue((vendorId, deviceId), out var exact))
        {
            return exact;
        }

        // Virtualized host controllers
        if (vendorId is VendorVmware or VendorQemu or VendorMicrosoft)
        {
            return new XhciOriginClassification(
                XhciControllerOrigin.Virtual,
                UsbNegotiatedSpeed.SuperSpeed5Gbps,
                $"Virtual xHCI controller ({vendorId:X4}:{deviceId:X4})");
        }

        // Structural PCI BDF heuristics strictly gated by VendorId!
        if (vendorId == VendorIntel && location is not null)
        {
            // Intel integrated CPU TCSS xHCI lives at Bus 0, Device 13 (0x0D)
            if (location.Bus == 0 && location.Device == 13)
            {
                return new XhciOriginClassification(
                    XhciControllerOrigin.CpuDirect,
                    UsbNegotiatedSpeed.SuperSpeedPlus10Gbps,
                    $"Intel CPU-Direct TCSS xHCI by PCI location ({location.FormatBdf()}, {vendorId:X4}:{deviceId:X4})");
            }

            // Intel PCH xHCI lives at Bus 0, Device 20 (0x14)
            if (location.Bus == 0 && location.Device == 20)
            {
                return new XhciOriginClassification(
                    XhciControllerOrigin.ChipsetPch,
                    UsbNegotiatedSpeed.SuperSpeedPlus10Gbps,
                    $"Intel PCH Chipset xHCI by PCI location ({location.FormatBdf()}, {vendorId:X4}:{deviceId:X4})");
            }

            if (!string.IsNullOrWhiteSpace(friendlyName) &&
                (friendlyName.Contains("Thunderbolt", StringComparison.OrdinalIgnoreCase) ||
                 friendlyName.Contains("USB4", StringComparison.OrdinalIgnoreCase)))
            {
                return new XhciOriginClassification(
                    XhciControllerOrigin.ThunderboltUsb4,
                    UsbNegotiatedSpeed.SuperSpeedPlus10Gbps,
                    $"Intel Thunderbolt/USB4 xHCI ({vendorId:X4}:{deviceId:X4})");
            }
        }

        if (vendorId == VendorAmd)
        {
            if (deviceId is >= 0x4300 and <= 0x43FF)
            {
                return new XhciOriginClassification(
                    XhciControllerOrigin.ChipsetPch,
                    UsbNegotiatedSpeed.SuperSpeedPlus10Gbps,
                    $"AMD Promontory Chipset xHCI range ({vendorId:X4}:{deviceId:X4})");
            }

            if (deviceId is (>= 0x1400 and <= 0x16FF))
            {
                return new XhciOriginClassification(
                    XhciControllerOrigin.CpuDirect,
                    UsbNegotiatedSpeed.SuperSpeedPlus10Gbps,
                    $"AMD CPU/SoC Direct xHCI range ({vendorId:X4}:{deviceId:X4})");
            }
        }

        if (vendorId is VendorAsmedia or VendorRenesas or VendorVia or VendorFresco or VendorNvidia)
        {
            return new XhciOriginClassification(
                XhciControllerOrigin.DiscreteAddIn,
                UsbNegotiatedSpeed.SuperSpeedPlus10Gbps,
                $"Discrete PCIe xHCI controller ({vendorId:X4}:{deviceId:X4})");
        }

        return new XhciOriginClassification(
            XhciControllerOrigin.Unknown,
            UsbNegotiatedSpeed.Unknown,
            $"Unclassified xHCI ({vendorId:X4}:{deviceId:X4}) at {location?.FormatBdf() ?? "unknown PCI location"}");
    }
}
