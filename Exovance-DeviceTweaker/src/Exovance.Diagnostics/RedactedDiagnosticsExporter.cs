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
        if (!string.IsNullOrWhiteSpace(Environment.MachineName) && Environment.MachineName.Length >= 3)
        {
            result = result.Replace(Environment.MachineName, "<MACHINE>", StringComparison.OrdinalIgnoreCase);
        }
        return result;
    }

    private static string FormatRss(RssState? state)
    {
        if (state is null) return "Unavailable";
        static string Number(int? value) => value?.ToString(CultureInfo.InvariantCulture) ?? "?";
        return $"Enabled={state.Enabled?.ToString() ?? "?"}, Profile={Number(state.Profile)}, CPU={Number(state.BaseProcessor)}..{Number(state.MaxProcessor)}, Queues={Number(state.NumQueues)}, MaxProcessors={Number(state.MaxProcessors)}";
    }

    public static string ExportSummary(HardwareSystemSnapshot snap)
    {
        ArgumentNullException.ThrowIfNull(snap);
        var sb = new StringBuilder();
        sb.AppendLine("=== EXOVANCE DEVICE TWEAKER 0.0.3 DIAGNOSTIC REPORT (REDACTED) ===");
        sb.AppendLine(CultureInfo.InvariantCulture, $"Captured UTC : {snap.CapturedAtUtc:O}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"CPU          : {snap.Cpu.BrandName} ({snap.Cpu.TotalPhysicalCores}C/{snap.Cpu.TotalLogicalCount}T)");
        sb.AppendLine(CultureInfo.InvariantCulture, $"Topology     : Hybrid={snap.Cpu.IsHybrid} (LP-E={snap.Cpu.HasLowPowerECores}), DualCCD={snap.Cpu.IsDualCcd}, MultiCCD={snap.Cpu.IsMultiCcd}, MultiGroup={snap.Cpu.IsMultiGroup}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"CPPC         : Available={snap.Cpu.CppcAvailable}, Complete={snap.Cpu.CppcComplete}");
        if (snap.ReservedCpuSets is { } rcs)
        {
            sb.AppendLine();
            sb.AppendLine("--- Reserved CPU Sets ---");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Registry source : {rcs.RegistrySource}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Registry value  : Raw={rcs.RawHexDisplay}, Editable={rcs.IsSupported}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Reserved CPUs   : {ReservedCpuSetsCodec.FormatProcessorList(rcs.LogicalProcessors)}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Live API source : {rcs.LiveApiSource}");
            if (ReservedCpuSetsGuard.HasLiveMapping(snap.Cpu))
                sb.AppendLine(CultureInfo.InvariantCulture, $"  Live RealTime   : {ReservedCpuSetsCodec.FormatProcessorList(rcs.EffectiveLiveRealTime)} | Allocated: {ReservedCpuSetsCodec.FormatProcessorList(rcs.EffectiveLiveAllocated)} | Parked: {ReservedCpuSetsCodec.FormatProcessorList(rcs.EffectiveLiveParked)}");
            if (!string.IsNullOrWhiteSpace(rcs.Warning))
            {
                sb.AppendLine(CultureInfo.InvariantCulture, $"  Note            : {rcs.Warning}");
            }
        }
        sb.AppendLine();

        sb.AppendLine("--- PCI devices / configured interrupts ---");
        foreach (var device in snap.Devices.Where(d => d.InstanceId.StartsWith(@"PCI\", StringComparison.OrdinalIgnoreCase)))
        {
            string irqCount = device.LiveIrqVectors.Count == 0 ? "Unknown" : device.LiveIrqVectors.Count.ToString(CultureInfo.InvariantCulture);
            sb.AppendLine(CultureInfo.InvariantCulture, $"[{device.Category}] {device.FriendlyName} ({device.VendorId:X4}:{device.DeviceId:X4}) @ {device.Location.FormatBdf()}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  PnP  |  Allocation={device.IrqEvidence ?? "Unknown"}, descriptors={device.IrqDescriptors?.ToString(CultureInfo.InvariantCulture) ?? "?"}, source={device.IrqSource ?? "Unavailable"}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Message limit={device.MsiLimit?.ToString(CultureInfo.InvariantCulture) ?? "Default/unread"}, hardware maximum={device.MsiMaxSupported?.ToString(CultureInfo.InvariantCulture) ?? "?"}");
            string support = device.MsiCapability switch
            {
                MsiCapability.MsiX => "MSI-X",
                MsiCapability.Msi => "MSI",
                _ => "Not confirmed"
            };
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Support={support}, MSI configured={device.MsiEnabled}, IRQ count={irqCount}, Policy={device.IrqPolicy}, Priority={device.IrqPriority}, Mask={(device.AffinityMask is ulong mask ? $"0x{mask:X}" : "Default")}");
        }

        sb.AppendLine();
        sb.AppendLine("--- xHCI Controllers ---");
        foreach (var c in snap.Usb.Controllers)
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"[{c.Origin}] {c.FriendlyName} ({c.VendorId:X4}:{c.ProductId:X4}) @ {c.Location.FormatBdf()}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  MSI={c.MsiEnabled}, Policy={c.IrqPolicy}, Prio={c.IrqPriority}, Mask={(c.AffinityMask.HasValue ? $"0x{c.AffinityMask.Value:X}" : "Default")}, Power={c.PowerSavingState}");
            foreach (var ep in c.RootPortDevices)
            {
                string port = ep.PortNumber > 0 ? ep.PortNumber.ToString(CultureInfo.InvariantCulture) : "Unknown";
                sb.AppendLine(CultureInfo.InvariantCulture, $"  Port {port} (Depth={ep.HubDepth}) [{ep.Role}] {ep.DeviceName} ({ep.VidPid}) {ep.NegotiatedSpeed}");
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
            sb.AppendLine(CultureInfo.InvariantCulture, $"[{(n.IsVirtual ? "VIRTUAL" : n.DriverModel.ToString())}] {n.FriendlyName} ({n.DriverFileName} v{n.DriverVersion})");
            if (n.IsVirtual) continue;
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Model evidence: {n.DriverModelEvidence}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  RSS registry: {FormatRss(n.RegistryRss)}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  RSS live: {FormatRss(n.LiveCimRss)}");
            foreach (var detail in n.RssDriftDetails)
                sb.AppendLine(CultureInfo.InvariantCulture, $"  ! {detail}");
        }

        return RedactSensitiveTokens(sb.ToString());
    }
}
