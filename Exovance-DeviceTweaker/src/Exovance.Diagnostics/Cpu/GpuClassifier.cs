using System.Text.RegularExpressions;
using Exovance.Core;

namespace Exovance.Diagnostics.Cpu;

public static partial class GpuClassifier
{
    private const ushort VendorIntel = 0x8086;
    private const ushort VendorAmd = 0x1002;
    private const ushort VendorNvidia = 0x10DE;
    private const ushort VendorMicrosoft = 0x1414;

    [GeneratedRegex(@"\b(A310|A380|A580|A750|A770|B570|B580|Pro\s+A\d+)\b", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex IntelDiscreteArcRegex();

    [GeneratedRegex(@"\b(UHD|HD\s+Graphics|Iris|Arc\(TM\)\s+Graphics|Arc\s+Graphics|Arc\s+1[34]0[VT])\b", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex IntelIntegratedRegex();

    [GeneratedRegex(@"\b(610M|660M|680M|740M|760M|780M|880M|890M|Radeon\(TM\)\s+Graphics|Radeon\s+Graphics|Vega\s+(3|6|7|8|9|10|11))\b", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex AmdIntegratedRegex();

    [GeneratedRegex(@"\b(RX\s+\d|Radeon\s+Pro\s+W|Instinct|FirePro)\b", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex AmdDiscreteRegex();

    [GeneratedRegex(@"\b(Microsoft\s+Basic|Parsec|VMware|VirtualBox|DisplayLink|Indirect\s+Display|Meta\s+Virtual|Citrix|LuminonCore)\b", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex VirtualDisplayRegex();

    public static GpuClass Classify(string instanceId, string friendlyName, ushort vendorId, PciLocationInfo? location = null)
    {
        var name = friendlyName ?? string.Empty;
        var id = instanceId ?? string.Empty;

        if (!id.StartsWith("PCI\\", StringComparison.OrdinalIgnoreCase) ||
            vendorId == VendorMicrosoft ||
            VirtualDisplayRegex().IsMatch(name))
        {
            return GpuClass.Virtual;
        }

        if (vendorId == VendorNvidia)
        {
            return GpuClass.Discrete;
        }

        if (vendorId == VendorIntel)
        {
            if (IntelDiscreteArcRegex().IsMatch(name))
            {
                return GpuClass.Discrete;
            }

            // Standard Intel iGPU lives on PCI Bus 0, Device 2, Function 0 (including Meteor/Arrow/Lunar Lake Arc iGPUs)
            if (location is { Bus: 0, Device: 2 } || IntelIntegratedRegex().IsMatch(name))
            {
                return GpuClass.Integrated;
            }

            return GpuClass.Unknown;
        }

        if (vendorId == VendorAmd)
        {
            if (AmdDiscreteRegex().IsMatch(name))
            {
                return GpuClass.Discrete;
            }

            if (AmdIntegratedRegex().IsMatch(name))
            {
                return GpuClass.Integrated;
            }

            // Discrete Radeon cards sit behind downstream PCIe bridges (Bus >= 1), though APUs can sit on internal bus too.
            return GpuClass.Discrete;
        }

        return GpuClass.Unknown;
    }
}
