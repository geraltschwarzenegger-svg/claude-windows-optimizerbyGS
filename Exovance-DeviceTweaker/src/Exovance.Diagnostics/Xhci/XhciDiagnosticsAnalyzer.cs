using Exovance.Core;

namespace Exovance.Diagnostics.Xhci;

public static class XhciDiagnosticsAnalyzer
{
    public const string ImodUserModeHonestNote =
        "Pure user-mode: xHCI IMOD (MMIO BAR0+RT+0x24) is kernel-protected. Exovance never uses KDU/BYOVD to preserve HVCI and anti-cheat safety.";

    public static (IReadOnlyList<XhciControllerSnapshot> EnrichedControllers, IReadOnlyList<XhciDiagnosticFinding> GlobalFindings)
        Analyze(IReadOnlyList<XhciControllerSnapshot> controllers)
    {
        ArgumentNullException.ThrowIfNull(controllers);

        var unusedCpuDirect = controllers
            .Where(c => c.Origin == XhciControllerOrigin.CpuDirect && c.IsUnused)
            .ToList();

        var enriched = new List<XhciControllerSnapshot>(controllers.Count);
        var globalFindings = new List<XhciDiagnosticFinding>();

        foreach (var ctrl in controllers)
        {
            var findings = new List<XhciDiagnosticFinding>();
            var endpoints = ctrl.FlattenEndpoints().ToList();

            var miceAndDongles = endpoints
                .Where(e => e.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle)
                .ToList();

            var keyboards = endpoints
                .Where(e => e.Role == UsbDeviceRole.Keyboard)
                .ToList();

            var heavyContenders = endpoints
                .Where(e => e.Role is UsbDeviceRole.Audio or UsbDeviceRole.AudioDuplex or UsbDeviceRole.Microphone or UsbDeviceRole.Camera or UsbDeviceRole.Storage)
                .ToList();

            // 0. USB descriptor / enumeration failures (e.g. Unknown USB Device 0000:0002)
            foreach (var failed in endpoints.Where(e => e.HasDescriptorError))
            {
                string portLabel = failed.PortPath ?? (failed.KnownPortNumber.HasValue ? $"Port {failed.KnownPortNumber}" : "Unknown port");
                findings.Add(new XhciDiagnosticFinding(
                    "XHCI_DESCRIPTOR_FAILURE",
                    XhciFindingSeverity.Critical,
                    $"USB descriptor/enumeration failure on {portLabel} ({failed.VidPid})",
                    $"'{failed.DeviceName}' reported {failed.ConnectionStatus}" +
                    (failed.DescriptorErrorCode.HasValue ? $" (code {failed.DescriptorErrorCode.Value})" : "") +
                    (string.IsNullOrWhiteSpace(failed.DescriptorErrorDetail) ? "." : $": {failed.DescriptorErrorDetail}"),
                    "Unplug and re-seat the USB cable, try a different rear motherboard port, or replace a faulty cable/hub. A failing USB device can trigger repeated host resets."));
            }

            // 1. High-rate mouse contention on shared xHCI controller (including audio/mic + keyboard co-location)
            if (miceAndDongles.Count > 0 && heavyContenders.Count > 0)
            {
                bool isHighRate = ctrl.HasHighRateGamingMouse;
                var contenderNames = string.Join(", ", heavyContenders.Select(x => x.DeviceName).Distinct().Take(3));
                string kbNote = keyboards.Count > 0 ? $" Also sharing with {keyboards.Count} keyboard(s) ({keyboards[0].DeviceName})." : "";
                findings.Add(new XhciDiagnosticFinding(
                    "XHCI_SHARED_CONTENTION",
                    isHighRate ? XhciFindingSeverity.Critical : XhciFindingSeverity.Warning,
                    isHighRate
                        ? "High-polling mouse shares xHCI controller with heavy I/O devices"
                        : "Mouse shares xHCI controller with audio/camera/storage traffic",
                    $"Controller '{ctrl.FriendlyName}' services mouse/dongle alongside: {contenderNames}.{kbNote} Shared hardware alone does not establish a latency problem.",
                    unusedCpuDirect.Count > 0
                        ? $"Move your mouse/dongle to unused CPU-Direct xHCI '{unusedCpuDirect[0].FriendlyName}' ({unusedCpuDirect[0].Location.FormatBdf()})."
                        : "Move audio, microphone, webcam, or USB drives to a different xHCI controller (e.g., front-panel or secondary chipset ports)."));
            }

            // 2. Unused CPU-Direct xHCI recommendation
            if (miceAndDongles.Count > 0 &&
                ctrl.Origin is XhciControllerOrigin.ChipsetPch or XhciControllerOrigin.DiscreteAddIn &&
                unusedCpuDirect.Count > 0)
            {
                var targetCpu = unusedCpuDirect[0];
                var f = new XhciDiagnosticFinding(
                    "XHCI_UNUSED_CPU_DIRECT_AVAILABLE",
                    XhciFindingSeverity.Warning,
                    "Mouse is on Chipset/Add-In xHCI while a CPU-Direct xHCI is unused",
                    $"Mouse/dongle currently sits on '{ctrl.FriendlyName}' ({ctrl.Origin}), adding a DMI/chipset hop while '{targetCpu.FriendlyName}' ({targetCpu.Location.FormatBdf()}) is completely idle.",
                    $"Try plugging the mouse/dongle into a CPU-Direct motherboard port routed to '{targetCpu.FriendlyName}' for lowest bus latency and zero sharing.");
                findings.Add(f);
                globalFindings.Add(f);
            }

            // 3. Speed downgrade detection (EX_V2 capability vs operating speed, or gaming mouse stuck on 1.5/12 Mbps when 2K–8K)
            foreach (var ep in endpoints)
            {
                if (ep.IsSpeedDowngraded)
                {
                    findings.Add(new XhciDiagnosticFinding(
                        "XHCI_SPEED_DOWNGRADE",
                        XhciFindingSeverity.Warning,
                        $"USB speed downgrade detected on '{ep.DeviceName}'",
                        $"Operating at {ep.NegotiatedSpeed} on port {ep.PortNumber}, below device capability ({ep.MaxSupportedSpeed}).",
                        "Check cable quality, avoid unpowered/USB 2.0 hubs, or plug directly into a USB 3.x rear motherboard port."));
                }
                else if (ep.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle &&
                         ep.LivePollingHz is >= 2000.0 &&
                         ep.NegotiatedSpeed is UsbNegotiatedSpeed.LowSpeed or UsbNegotiatedSpeed.FullSpeed12Mbps)
                {
                    findings.Add(new XhciDiagnosticFinding(
                        "XHCI_HIGH_RATE_ON_FULLSPEED",
                        XhciFindingSeverity.Critical,
                        $"High-rate mouse ({ep.LivePollingHz:0} Hz) is capped by USB {ep.NegotiatedSpeed}",
                        $"'{ep.DeviceName}' requires USB 2.0 High-Speed (480 Mbps, 125us microframes) for true >1000 Hz polling, but is negotiating {ep.NegotiatedSpeed}.",
                        "Connect the dongle directly to a USB 2.0/3.x High-Speed root port with the original cable."));
                }

                // 4. External hub hop latency for gaming mice
                if (ep.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle && ep.HubDepth >= 1)
                {
                    findings.Add(new XhciDiagnosticFinding(
                        "XHCI_HUB_HOP_LATENCY",
                        XhciFindingSeverity.Warning,
                        $"Mouse/dongle sits behind {ep.HubDepth} external USB hub(s)",
                        $"'{ep.DeviceName}' is connected at hub depth {ep.HubDepth} (port {ep.PortNumber}), adding Transaction Translator / hub scheduling latency.",
                        "Plug the mouse or 2K–8K receiver directly into a rear motherboard root port."));
                }
            }

            // 5. MSI disabled on MSI-capable xHCI
            if (ctrl.MsiCapability != MsiCapability.None && !ctrl.MsiEnabled)
            {
                findings.Add(new XhciDiagnosticFinding(
                    "XHCI_MSI_DISABLED",
                    XhciFindingSeverity.Warning,
                    "MSI is not confirmed in the controller settings",
                    $"'{ctrl.FriendlyName}' advertises {ctrl.MsiCapability} but the registry has no readable MSI enable flag.",
                    "Check the active resource allocation and driver settings before making changes."));
            }

            // 6. Active gaming xHCI pinned to Core 0
            if (!ctrl.IsUnused && ctrl.AffinityGroup == 0 && ctrl.AffinityMask is ulong mask && (mask & 1UL) != 0)
            {
                findings.Add(new XhciDiagnosticFinding(
                    "XHCI_CORE0_PINNED",
                    miceAndDongles.Count > 0 ? XhciFindingSeverity.Warning : XhciFindingSeverity.Info,
                    "Active xHCI controller IRQ is pinned to CPU 0",
                    $"'{ctrl.FriendlyName}' mask 0x{mask:X} includes CPU 0, which handles Windows system timers and default DPCs.",
                    "Move this xHCI controller off CPU 0 to a dedicated non-0 core."));
            }

            // 7. Power saving enabled on active mouse/keyboard xHCI
            if ((miceAndDongles.Count > 0 || endpoints.Any(e => e.Role == UsbDeviceRole.Keyboard)) &&
                (ctrl.PowerSavingState == PowerSavingSupportState.Enabled || ctrl.UsbSelectiveSuspendEnabled == true))
            {
                findings.Add(new XhciDiagnosticFinding(
                    "XHCI_POWER_SAVING_ENABLED",
                    XhciFindingSeverity.Info,
                    "Power Saving / Selective Suspend is active on gaming input xHCI",
                    $"'{ctrl.FriendlyName}' allows link/controller power down during brief idle periods.",
                    "Disable Power Saving on the primary mouse/keyboard xHCI controller to prevent wake-up micro-stutters."));
            }

            enriched.Add(ctrl with
            {
                ImodUserModeStatus = string.IsNullOrWhiteSpace(ctrl.ImodUserModeStatus)
                    ? ImodUserModeHonestNote
                    : ctrl.ImodUserModeStatus,
                Findings = findings
            });
        }

        // Global summary if no CPU-Direct controllers exist or multiple high-rate mice collide
        if (controllers.Count > 0 && controllers.All(c => c.Origin == XhciControllerOrigin.ChipsetPch))
        {
            globalFindings.Add(new XhciDiagnosticFinding(
                "XHCI_CHIPSET_ONLY_PLATFORM",
                XhciFindingSeverity.Info,
                "Platform exposes Chipset xHCI controller(s) only",
                "No CPU-Direct xHCI controllers were detected on this system (normal for Intel 10th/11th gen desktop platforms such as Z490/B460).",
                "Focus on keeping MSI enabled, disabling xHCI Power Saving on the mouse controller, and isolating the xHCI IRQ on a dedicated non-0 core."));
        }

        return (enriched, globalFindings);
    }
}
