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

            double maxRate = matchedRaw.Max(r => r.EffectiveHz);
            var unambiguous = ctrl.FlattenEndpoints()
                .GroupBy(e => (e.VendorId, e.ProductId))
                .Where(g => g.Count() == 1)
                .Select(g => g.Key)
                .ToHashSet();

            var vidPidRates = new Dictionary<(ushort Vid, ushort Pid), double>();
            foreach (var r in matchedRaw)
            {
                var (vid, pid) = XhciInstanceIdParser.ParseUsbIds(r.PnpInstanceId ?? r.DevicePath);
                if (vid != 0 && unambiguous.Contains((vid, pid)))
                {
                    double hz = r.EffectiveHz;
                    if (!vidPidRates.TryGetValue((vid, pid), out double existing) || hz > existing)
                    {
                        vidPidRates[(vid, pid)] = hz;
                    }
                }
            }

            var updatedEndpoints = ctrl.RootPortDevices
                .Select(ep => EnrichEndpoint(ep, vidPidRates))
                .ToList();

            updatedControllers.Add(ctrl with
            {
                DetectedMaxPollingHz = maxRate > 0 ? maxRate : null,
                RootPortDevices = updatedEndpoints
            });
        }

        var (reanalyzed, globalFindings) = XhciDiagnosticsAnalyzer.Analyze(updatedControllers);
        return new UsbTopologySnapshot(DateTimeOffset.UtcNow, reanalyzed, globalFindings);
    }

    private static UsbEndpointNode EnrichEndpoint(
        UsbEndpointNode ep,
        Dictionary<(ushort Vid, ushort Pid), double> vidPidRates)
    {
        double? rate = vidPidRates.TryGetValue((ep.VendorId, ep.ProductId), out double hz) && hz > 0
            ? hz : null;

        var children = ep.Children.Count == 0
            ? ep.Children
            : ep.Children.Select(c => EnrichEndpoint(c, vidPidRates)).ToList();

        return ep with { LivePollingHz = rate, Children = children };
    }
}
