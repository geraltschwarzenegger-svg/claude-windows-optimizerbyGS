using System.Globalization;
using System.Text;
using System.Text.RegularExpressions;
using Exovance.Core;
using Exovance.Diagnostics.Irq;

namespace Exovance.Diagnostics;

/// <summary>
/// Produces a privacy-safe, redacted diagnostic report (strips Windows usernames, machine names,
/// interface GUIDs, MAC-like tokens, and long USB serial strings) while preserving VID/PID,
/// driver filenames, versions, error codes, USB tree, RSS live diagnostics, and completed tests.
/// </summary>
public static partial class RedactedDiagnosticsExporter
{
    [GeneratedRegex(@"\\Users\\[^\\/\s]+", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex UserPathRegex();

    [GeneratedRegex(@"((?:USB|HID|PCI)\\(?:VID|VEN)_[0-9A-F]{4}&(?:PID|DEV)_[0-9A-F]{4}[^\s\\]*\\)([^\s\\]+)", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex UsbSerialRegex();

    [GeneratedRegex(@"\{?\b[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}\b\}?", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex GuidTokenRegex();

    [GeneratedRegex(@"\b(?:[0-9A-F]{2}[:-]){5}[0-9A-F]{2}\b", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex MacTokenRegex();

    public static string RedactSensitiveTokens(string rawText)
    {
        if (string.IsNullOrEmpty(rawText))
        {
            return string.Empty;
        }

        var result = UserPathRegex().Replace(rawText, @"\Users\<REDACTED>");
        result = UsbSerialRegex().Replace(result, "$1<SERIAL_REDACTED>");
        result = GuidTokenRegex().Replace(result, "{<GUID_REDACTED>}");
        result = MacTokenRegex().Replace(result, "<MAC_REDACTED>");
        if (!string.IsNullOrWhiteSpace(Environment.MachineName) && Environment.MachineName.Length >= 3)
        {
            result = result.Replace(Environment.MachineName, "<MACHINE>", StringComparison.OrdinalIgnoreCase);
        }
        return result;
    }

    private static string FormatRss(RssState? state, LiveRssDiagnostic? diag = null)
    {
        if (state is null)
        {
            if (diag is null) return "Unavailable";
            string reasonSuffix = string.IsNullOrWhiteSpace(diag.Reason) ? "" : $" — {diag.Reason}";
            return string.Create(CultureInfo.InvariantCulture,
                $"Unavailable [Code={diag.Code}, Elapsed={diag.ElapsedMs}ms, At={diag.QueriedAtUtc:u}]{reasonSuffix}");
        }

        static string Num(int? value) => value?.ToString(CultureInfo.InvariantCulture) ?? "?";
        string baseStr = state.BaseProcessorGroup.HasValue ? $"{state.BaseProcessorGroup.Value}:{Num(state.BaseProcessor)}" : Num(state.BaseProcessor);
        string maxStr = state.MaxProcessorGroup.HasValue ? $"{state.MaxProcessorGroup.Value}:{Num(state.MaxProcessor)}" : Num(state.MaxProcessor);
        string indir = state.IndirectionProcessors is { Count: > 0 }
            ? $", Indir=[{string.Join(",", state.IndirectionProcessors.Take(16))}]"
            : state.IndirectionTableEntryCount is > 0
                ? $", IndirEntries={state.IndirectionTableEntryCount}"
                : "";
        string src = diag is not null
            ? $" [Code={diag.Code}, Source={diag.CimSourceValue?.ToString(CultureInfo.InvariantCulture) ?? "None"}, Elapsed={diag.ElapsedMs}ms]"
            : "";

        return string.Create(CultureInfo.InvariantCulture,
            $"Enabled={state.Enabled?.ToString() ?? "?"}, Profile={Num(state.Profile)}, CPU={baseStr}..{maxStr}, Queues={Num(state.NumQueues)}, MaxProcessors={Num(state.MaxProcessors)}{indir}{src}");
    }

    private static void AppendDriverLine(StringBuilder sb, string indent, DeviceDriverDetails? drv)
    {
        if (drv is null) return;
        string date = drv.DriverDate.HasValue ? drv.DriverDate.Value.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture) : "Unknown";
        string verDiff = drv.HasPackageSysVersionMismatch ? " [PKG!=SYS]" : "";
        sb.AppendLine(CultureInfo.InvariantCulture,
            $"{indent}Driver: Service={drv.ServiceName ?? "?"}, SYS={drv.SysFileName ?? "?"} (file v{drv.SysFileVersion ?? "?"}), INF={drv.InfName ?? "?"} (pkg v{drv.PackageVersion ?? "?"}{verDiff}, {date}), Provider={drv.Provider ?? "?"}");
        sb.AppendLine(CultureInfo.InvariantCulture,
            $"{indent}Signature: {drv.SignatureStatus}, Signer={drv.SignerName ?? "Unknown"}, Source={drv.SignatureSource ?? "Unknown"}");
        if (!string.IsNullOrWhiteSpace(drv.DiagnosticNote))
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"{indent}Driver note: {drv.DiagnosticNote}");
        }
    }

    private static void AppendUsbEndpoints(StringBuilder sb, IReadOnlyList<UsbEndpointNode> nodes, int indentLevel)
    {
        string indent = new(' ', indentLevel * 2);
        foreach (var ep in nodes)
        {
            string port = ep.KnownPortNumber.HasValue ? ep.KnownPortNumber.Value.ToString(CultureInfo.InvariantCulture) : "Unknown";
            string path = string.IsNullOrWhiteSpace(ep.PortPath) ? $"Port {port}" : ep.PortPath;
            string status = ep.HasDescriptorError
                ? $" [ERROR {ep.ConnectionStatus}" + (ep.DescriptorErrorCode.HasValue ? $" code={ep.DescriptorErrorCode.Value}" : "") + "]"
                : "";
            string poll = ep.LivePollingHz is > 0
                ? $" live={ep.LivePollingHz.Value:0}Hz"
                : ep.DescriptorMaxPollingHz is > 0
                    ? $" descMax={ep.DescriptorMaxPollingHz.Value:0}Hz"
                    : "";
            string drv = !string.IsNullOrWhiteSpace(ep.DriverServiceName) ? $" svc={ep.DriverServiceName}" : "";
            sb.AppendLine(CultureInfo.InvariantCulture,
                $"{indent}{path} (Depth={ep.HubDepth}) [{ep.Role}] {ep.DeviceName} ({ep.VidPid}) {ep.NegotiatedSpeed}{poll}{drv}{status}");
            if (!string.IsNullOrWhiteSpace(ep.DescriptorErrorDetail))
            {
                sb.AppendLine(CultureInfo.InvariantCulture, $"{indent}  Error detail: {ep.DescriptorErrorDetail}");
            }
            AppendDriverLine(sb, indent + "  ", ep.DriverDetails);
            if (ep.Children.Count > 0)
            {
                AppendUsbEndpoints(sb, ep.Children, indentLevel + 1);
            }
        }
    }

    public static string ExportSummary(
        HardwareSystemSnapshot snap,
        InterruptTraceResult? completedIrqTrace = null,
        RawInputSnapshot? completedMouseTest = null,
        string? postRebootVerificationSummary = null)
    {
        ArgumentNullException.ThrowIfNull(snap);
        var sb = new StringBuilder();
        sb.AppendLine("=== EXOVANCE DEVICE TWEAKER 0.0.4 DIAGNOSTIC REPORT (REDACTED) ===");
        sb.AppendLine(CultureInfo.InvariantCulture, $"Captured UTC : {snap.CapturedAtUtc:O}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"CPU          : {snap.Cpu.BrandName} ({snap.Cpu.TotalPhysicalCores}C/{snap.Cpu.TotalLogicalCount}T)");
        sb.AppendLine(CultureInfo.InvariantCulture, $"Topology     : Hybrid={snap.Cpu.IsHybrid} (LP-E={snap.Cpu.HasLowPowerECores}), DualCCD={snap.Cpu.IsDualCcd}, MultiCCD={snap.Cpu.IsMultiCcd}, MultiGroup={snap.Cpu.IsMultiGroup}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"CPPC         : Available={snap.Cpu.CppcAvailable}, Complete={snap.Cpu.CppcComplete}");

        if (!string.IsNullOrWhiteSpace(postRebootVerificationSummary))
        {
            sb.AppendLine();
            sb.AppendLine("--- Post-Reboot / Last Apply Verification ---");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  {postRebootVerificationSummary}");
        }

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
            AppendDriverLine(sb, "  ", device.DriverDetails);
        }

        sb.AppendLine();
        sb.AppendLine("--- xHCI Controllers & USB Tree ---");
        foreach (var c in snap.Usb.Controllers)
        {
            string hubSummary = c.RootHub is { TotalPorts: > 0 } rh
                ? $"RootHub ports={rh.TotalPorts} (connected={rh.ConnectedPortCount}, failed={rh.FailedPortCount})"
                : "RootPorts=Unknown";
            sb.AppendLine(CultureInfo.InvariantCulture, $"[{c.Origin}] {c.FriendlyName} ({c.VendorId:X4}:{c.ProductId:X4}) @ {c.Location.FormatBdf()} · {hubSummary}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  MSI={c.MsiEnabled}, Policy={c.IrqPolicy}, Prio={c.IrqPriority}, Mask={(c.AffinityMask.HasValue ? $"0x{c.AffinityMask.Value:X}" : "Default")}, Power={c.PowerSavingState}");
            if (!string.IsNullOrWhiteSpace(c.RootHub?.DiagnosticError))
            {
                sb.AppendLine(CultureInfo.InvariantCulture, $"  RootHub probe note: {c.RootHub.DiagnosticError}");
            }
            AppendUsbEndpoints(sb, c.RootPortDevices, indentLevel: 1);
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
            AppendDriverLine(sb, "  ", n.DriverDetails);
            if (n.RssCapabilities is { } caps)
            {
                sb.AppendLine(CultureInfo.InvariantCulture, $"  RSS capabilities: {caps.Evidence}");
            }
            sb.AppendLine(CultureInfo.InvariantCulture, $"  RSS registry: {FormatRss(n.RegistryRss)}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  RSS {(n.LiveCimRss is { CimSource: not 2 } ? "CIM (unconfirmed)" : "live")}: {FormatRss(n.LiveCimRss, n.LiveRssDiagnostic)}");
            if (n.LiveRssDiagnostic is { Reason: not null } diag && n.LiveCimRss is not null)
            {
                sb.AppendLine(CultureInfo.InvariantCulture, $"  RSS live note: {diag.Reason}");
            }
            // Never infer RSS queues from MSI-X vector count!
            if (n.RegistryRss.NumQueues.HasValue && n.LiveCimRss is not { CimSource: 2, NumQueues: > 0 })
            {
                sb.AppendLine("  Note: Live active RSS queue count is unconfirmed; MSI-X IRQ count does not confirm active RSS queues.");
            }
            foreach (var detail in n.RssDriftDetails)
                sb.AppendLine(CultureInfo.InvariantCulture, $"  ! {detail}");
        }

        sb.AppendLine();
        sb.AppendLine("--- Completed ISR / DPC Capture ---");
        if (completedIrqTrace is not null)
        {
            sb.AppendLine(completedIrqTrace.Report().TrimEnd());
        }
        else
        {
            sb.AppendLine("  Not run in this session.");
        }

        sb.AppendLine();
        sb.AppendLine("--- Completed Mouse Polling (RawInput) Test ---");
        if (completedMouseTest is { Devices.Count: > 0 })
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Captured UTC: {completedMouseTest.CapturedAtUtc:O}");
            foreach (var m in completedMouseTest.Devices)
            {
                sb.AppendLine(CultureInfo.InvariantCulture,
                    $"  {m.FriendlyName}: Effective={m.EffectiveHz:F1} Hz, Peak={m.PeakHz:F1} Hz, Tier={m.StableTier}, Median={m.MedianIntervalMs:F3} ms, P99={m.P99IntervalMs:F3} ms, Jitter={m.JitterMs:F3} ms, Samples={m.TotalSamples}, Batched={m.BatchedPacketsCount}, VerifiedSource={m.IsSourceVerified}");
            }
        }
        else
        {
            sb.AppendLine("  Not run in this session.");
        }

        return RedactSensitiveTokens(sb.ToString());
    }
}
