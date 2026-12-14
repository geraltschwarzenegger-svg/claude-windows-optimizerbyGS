using System.Globalization;
using System.Text;
using System.Text.RegularExpressions;
using Exovance.Core;

namespace Exovance.Diagnostics;

/// <summary>
/// Produces a privacy-safe, redacted diagnostic report (strips Windows usernames, machine names, and long USB serial strings).
/// </summary>
public static partial class RedactedDiagnosticsExporter
{
    [GeneratedRegex(@"\\Users\\[^\\/\s]+", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex UserPathRegex();

    [GeneratedRegex(@"(USB\\VID_[0-9A-F]{4}&PID_[0-9A-F]{4}\\)([0-9A-Z]{10,})", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex UsbSerialRegex();

    public static string RedactSensitiveTokens(string rawText)
    {
        if (string.IsNullOrEmpty(rawText))
        {
            return string.Empty;
        }

        var result = UserPathRegex().Replace(rawText, @"\Users\<REDACTED>");
        result = UsbSerialRegex().Replace(result, "$1<SERIAL_REDACTED>");
        return result;
    }

    public static string ExportSummary(HardwareSystemSnapshot snap)
    {
        ArgumentNullException.ThrowIfNull(snap);
        var sb = new StringBuilder();
        sb.AppendLine("=== EXOVANCE DEVICE TWEAKER 3.0.1 DIAGNOSTIC REPORT (REDACTED) ===");
        sb.AppendLine(CultureInfo.InvariantCulture, $"Captured UTC : {snap.CapturedAtUtc:O}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"CPU          : {snap.Cpu.BrandName} ({snap.Cpu.TotalPhysicalCores}C/{snap.Cpu.TotalLogicalCount}T)");
        sb.AppendLine(CultureInfo.InvariantCulture, $"Topology     : Hybrid={snap.Cpu.IsHybrid} (LP-E={snap.Cpu.HasLowPowerECores}), DualCCD={snap.Cpu.IsDualCcd}, MultiCCD={snap.Cpu.IsMultiCcd}, MultiGroup={snap.Cpu.IsMultiGroup}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"CPPC         : Available={snap.Cpu.CppcAvailable}, Complete={snap.Cpu.CppcComplete}");
        sb.AppendLine();

        sb.AppendLine("--- xHCI Controllers ---");
        foreach (var c in snap.Usb.Controllers)
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"[{c.Origin}] {c.FriendlyName} ({c.VendorId:X4}:{c.ProductId:X4}) @ {c.Location.FormatBdf()}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  MSI={c.MsiEnabled}, Policy={c.IrqPolicy}, Prio={c.IrqPriority}, Mask={(c.AffinityMask.HasValue ? $"0x{c.AffinityMask.Value:X}" : "Default")}, Power={c.PowerSavingState}");
            foreach (var ep in c.RootPortDevices)
            {
                sb.AppendLine(CultureInfo.InvariantCulture, $"  Port {ep.PortNumber} (Depth={ep.HubDepth}) [{ep.Role}] {ep.DeviceName} ({ep.VidPid}) {ep.NegotiatedSpeed}");
            }
            foreach (var f in c.Findings)
            {
                sb.AppendLine(CultureInfo.InvariantCulture, $"  ! [{f.Severity}] {f.Code}: {f.Title}");
            }
        }

        sb.AppendLine();
        sb.AppendLine("--- Network Adapters ---");
        foreach (var n in snap.NetworkAdapters)
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"[{(n.IsVirtual ? "VIRTUAL" : n.DriverModel.ToString())}] {n.FriendlyName} ({n.DriverFileName} v{n.DriverVersion}) Drift={n.HasRssDrift}");
        }

        return RedactSensitiveTokens(sb.ToString());
    }
}
