using Exovance.Core;

namespace Exovance.Diagnostics.Xhci;

/// <summary>
/// Merges live Raw Input mouse telemetry (125-8000 Hz) onto the exact bound xHCI controller
/// and USB endpoint, then re-runs XhciDiagnosticsAnalyzer so contention &amp; Full-Speed bottlenecks
/// appear immediately as soon as the user moves a 2K-8K Hz mouse.
/// </summary>
public static class XhciLiveTelemetryMerger
{
    public static UsbTopologySnapshot MergeAndReanalyze(
        UsbTopologySnapshot usb,
        RawInputSnapshot rawInput)
    {
        ArgumentNullException.ThrowIfNull(usb);
        ArgumentNullException.ThrowIfNull(rawInput);

        if (rawInput.Devices.Count == 0 || usb.Controllers.Count == 0)
        {
            return usb;
        }

        // Index active verified raw-input telemetry by bound xHCI controller & VID:PID
        var byXhci = rawInput.Devices
            .Where(d => d.IsSourceVerified && !string.IsNullOrWhiteSpace(d.BoundXhciInstanceId))
            .GroupBy(d => d.BoundXhciInstanceId!, StringComparer.OrdinalIgnoreCase)
            .ToDictionary(g => g.Key, g => g.ToList(), StringComparer.OrdinalIgnoreCase);

        if (byXhci.Count == 0)
        {
            return usb;
        }

        var updatedControllers = new List<XhciControllerSnapshot>(usb.Controllers.Count);

        foreach (var ctrl in usb.Controllers)
        {
            if (!byXhci.TryGetValue(ctrl.InstanceId, out var matchedRaw) || matchedRaw.Count == 0)
            {
                updatedControllers.Add(ctrl);
                continue;
            }

            double maxRate = matchedRaw.Max(r => Math.Max(r.EffectiveHz, (double)r.StableTier));
            double? mergedControllerMax = maxRate > 0
                ? Math.Max(ctrl.DetectedMaxPollingHz ?? 0.0, maxRate)
                : ctrl.DetectedMaxPollingHz;

            var vidPidRates = new Dictionary<(ushort Vid, ushort Pid), double>();
            foreach (var r in matchedRaw)
            {
                var (vid, pid) = XhciInstanceIdParser.ParseUsbIds(r.PnpInstanceId ?? r.DevicePath);
                if (vid != 0)
                {
                    double hz = Math.Max(r.EffectiveHz, (double)r.StableTier);
                    if (!vidPidRates.TryGetValue((vid, pid), out double existing) || hz > existing)
                    {
                        vidPidRates[(vid, pid)] = hz;
                    }
                }
            }

            var updatedEndpoints = ctrl.RootPortDevices
                .Select(ep => EnrichEndpoint(ep, vidPidRates, maxRate))
                .ToList();

            updatedControllers.Add(ctrl with
            {
                DetectedMaxPollingHz = mergedControllerMax,
                RootPortDevices = updatedEndpoints
            });
        }

        var (reanalyzed, globalFindings) = XhciDiagnosticsAnalyzer.Analyze(updatedControllers);
        return new UsbTopologySnapshot(DateTimeOffset.UtcNow, reanalyzed, globalFindings);
    }

    private static UsbEndpointNode EnrichEndpoint(
        UsbEndpointNode ep,
        Dictionary<(ushort Vid, ushort Pid), double> vidPidRates,
        double controllerMaxHz)
    {
        double? rate = ep.LivePollingHz;
        if (vidPidRates.TryGetValue((ep.VendorId, ep.ProductId), out double exactHz) && exactHz > 0)
        {
            rate = Math.Max(rate ?? 0.0, exactHz);
        }
        else if (ep.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle && controllerMaxHz > 0)
        {
            rate = Math.Max(rate ?? 0.0, controllerMaxHz);
        }

        var children = ep.Children.Count == 0
            ? ep.Children
            : ep.Children.Select(c => EnrichEndpoint(c, vidPidRates, controllerMaxHz)).ToList();

        return ep with { LivePollingHz = rate, Children = children };
    }
}
