using System.Collections.Concurrent;
using System.Runtime.InteropServices;
using Exovance.Core;
using Exovance.Diagnostics.Xhci;
using Exovance.Windows;

namespace Exovance.Diagnostics.RawInput;

public static class RawInputDeviceBinder
{
    public static (string? PnpInstanceId, string? BoundXhciInstanceId, bool IsVerified) ResolveToXhci(
        string? rawDevicePath,
        Func<string, IReadOnlyList<string>> ancestorWalker,
        IReadOnlySet<string> knownXhciInstanceIds)
    {
        ArgumentNullException.ThrowIfNull(ancestorWalker);
        ArgumentNullException.ThrowIfNull(knownXhciInstanceIds);

        var pnpId = XhciInstanceIdParser.TryDeviceInterfacePathToPnpInstanceId(rawDevicePath);
        if (string.IsNullOrWhiteSpace(pnpId))
        {
            return (null, null, false);
        }

        var chain = ancestorWalker(pnpId);
        foreach (var ancestor in chain)
        {
            var upper = ancestor.Trim().ToUpperInvariant();
            if (knownXhciInstanceIds.Contains(upper))
            {
                return (pnpId, upper, true);
            }
        }

        // Fallback: check if any PCI ancestor is an xHCI node even if not in pre-cached set
        var pciAncestor = chain.FirstOrDefault(a => a.StartsWith("PCI\\VEN_", StringComparison.OrdinalIgnoreCase));
        if (!string.IsNullOrWhiteSpace(pciAncestor))
        {
            return (pnpId, pciAncestor.ToUpperInvariant(), true);
        }

        return (pnpId, null, false);
    }
}

public sealed class RawInputMonitorWorker : IRawInputMonitor
{
    private sealed class TrackedDevice
    {
        public required nint Handle { get; init; }
        public required string DevicePath { get; init; }
        public string? PnpInstanceId { get; init; }
        public required string FriendlyName { get; init; }
        public string? BoundXhciInstanceId { get; init; }
        public string? BoundXhciName { get; init; }
        public bool IsSourceVerified { get; init; }
        public RawInputRateEstimator Estimator { get; } = new();
    }

    private readonly Dictionary<string, string> _xhciNamesByInstance;
    private readonly HashSet<string> _knownXhciIds;
    private readonly ConcurrentDictionary<nint, TrackedDevice> _devices = new();
    private readonly object _lifecycleLock = new();
    private readonly double _qpcInvFreq;
    private readonly byte[] _rawBuffer = new byte[64 * 1024];

    private Thread? _workerThread;
    private volatile bool _running;
    private volatile bool _disposed;

    public event Action<RawInputSnapshot>? SnapshotUpdated;
    public bool IsRunning => _running;

    public RawInputMonitorWorker(IEnumerable<XhciControllerSnapshot>? controllers = null)
    {
        _xhciNamesByInstance = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        _knownXhciIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        if (controllers is not null)
        {
            foreach (var c in controllers)
            {
                var id = c.InstanceId.Trim().ToUpperInvariant();
                _knownXhciIds.Add(id);
                _xhciNamesByInstance[id] = c.FriendlyName;
            }
        }

        long freq = NativeUserAndDpiApi.GetPerformanceFrequency();
        _qpcInvFreq = freq > 0 ? 1.0 / freq : 1.0 / 10_000_000.0;
    }

    public void StartMonitoring()
    {
        ObjectDisposedException.ThrowIf(_disposed, this);
        lock (_lifecycleLock)
        {
            if (_running)
            {
                return;
            }

            _running = true;
            _workerThread = new Thread(WorkerLoop)
            {
                Name = "Exovance.RawInputWorker",
                IsBackground = true
            };
            _workerThread.SetApartmentState(ApartmentState.STA);
            _workerThread.Start();
        }
    }

    public void StopMonitoring()
    {
        lock (_lifecycleLock)
        {
            if (!_running)
            {
                return;
            }

            _running = false;
            _workerThread?.Join(TimeSpan.FromMilliseconds(500));
            _workerThread = null;
        }
    }

    public RawInputSnapshot GetSnapshot()
    {
        double nowSec = NativeUserAndDpiApi.GetPerformanceCounter() * _qpcInvFreq;
        var list = new List<RawInputDeviceTelemetry>(_devices.Count);

        foreach (var dev in _devices.Values)
        {
            lock (dev.Estimator)
            {
                var (hz, median, p95, p99, jitter) = dev.Estimator.ComputeStats(nowSec);
                list.Add(new RawInputDeviceTelemetry(
                    dev.Handle,
                    dev.DevicePath,
                    dev.PnpInstanceId,
                    dev.FriendlyName,
                    dev.BoundXhciInstanceId,
                    dev.BoundXhciName,
                    dev.IsSourceVerified,
                    hz,
                    dev.Estimator.PeakHz,
                    median,
                    p95,
                    p99,
                    jitter,
                    dev.Estimator.TotalSamples,
                    dev.Estimator.BatchedPacketsCount,
                    dev.Estimator.ZeroDeltaFilteredCount,
                    dev.Estimator.StableTier,
                    dev.Estimator.LastActiveUtc));
            }
        }

        return new RawInputSnapshot(DateTimeOffset.UtcNow, _running, list);
    }

    private void WorkerLoop()
    {
        // Create dedicated background HWND_MESSAGE sink and register RIDEV_INPUTSINK for live mouse Raw Input.
        nint sinkHwnd = NativeUserAndDpiApi.CreateMessageOnlyWindow("ExovanceRawInputSink");
        bool registered = sinkHwnd != nint.Zero && NativeUserAndDpiApi.RegisterMouseInputSink(sinkHwnd, remove: false);

        try
        {
            var lastPublish = DateTimeOffset.UtcNow;

            while (_running)
            {
                if (sinkHwnd != nint.Zero)
                {
                    NativeUserAndDpiApi.PumpPendingMessages(sinkHwnd);
                }

                uint count = registered
                    ? NativeUserAndDpiApi.ReadRawInputBuffer(_rawBuffer, out uint bytesWritten)
                    : DrainUnregistered(out bytesWritten);

                if (count > 0 && count != uint.MaxValue && bytesWritten > 0)
                {
                    double nowSec = NativeUserAndDpiApi.GetPerformanceCounter() * _qpcInvFreq;
                    ProcessRawBuffer(nowSec, count, bytesWritten);
                }
                else
                {
                    Thread.Sleep(2);
                }

                var utcNow = DateTimeOffset.UtcNow;
                if ((utcNow - lastPublish).TotalMilliseconds >= 120)
                {
                    lastPublish = utcNow;
                    SnapshotUpdated?.Invoke(GetSnapshot());
                }
            }
        }
        finally
        {
            if (registered)
            {
                NativeUserAndDpiApi.RegisterMouseInputSink(nint.Zero, remove: true);
            }

            NativeUserAndDpiApi.DestroyMessageOnlyWindow(sinkHwnd);
        }
    }

    private static uint DrainUnregistered(out uint bytesWritten)
    {
        bytesWritten = 0;
        return 0;
    }

    private void ProcessRawBuffer(double batchTimestampSec, uint count, uint bytesWritten)
    {
        int headerSize = Marshal.SizeOf<RawInputHeader>();
        int offset = 0;
        var perDeviceValidCounts = new Dictionary<nint, int>();
        var perDeviceZeroCounts = new Dictionary<nint, int>();

        for (uint i = 0; i < count && offset + headerSize <= bytesWritten; i++)
        {
            var header = MemoryMarshal.Read<RawInputHeader>(_rawBuffer.AsSpan(offset, headerSize));
            if (header.Size < headerSize || offset + header.Size > bytesWritten)
            {
                break;
            }

            if (header.Type == NativeUserAndDpiApi.RimTypeMouse &&
                offset + headerSize + Marshal.SizeOf<RawMouse>() <= bytesWritten)
            {
                var mouse = MemoryMarshal.Read<RawMouse>(_rawBuffer.AsSpan(offset + headerSize, Marshal.SizeOf<RawMouse>()));
                bool hasMotionOrClick = mouse.LastX != 0 || mouse.LastY != 0 || mouse.ButtonFlags != 0;
                if (hasMotionOrClick)
                {
                    perDeviceValidCounts[header.Device] = perDeviceValidCounts.GetValueOrDefault(header.Device) + 1;
                }
                else
                {
                    perDeviceZeroCounts[header.Device] = perDeviceZeroCounts.GetValueOrDefault(header.Device) + 1;
                }
            }

            offset += (int)header.Size;
        }

        var utcNow = DateTimeOffset.UtcNow;
        foreach (var (hDev, validCount) in perDeviceValidCounts)
        {
            var dev = GetOrBindDevice(hDev);
            lock (dev.Estimator)
            {
                dev.Estimator.RecordBatch(batchTimestampSec, validCount, utcNow);
            }
        }

        foreach (var (hDev, zeroCount) in perDeviceZeroCounts)
        {
            var dev = GetOrBindDevice(hDev);
            lock (dev.Estimator)
            {
                dev.Estimator.RecordZeroDeltaFiltered(zeroCount);
            }
        }
    }

    private TrackedDevice GetOrBindDevice(nint hDevice)
    {
        return _devices.GetOrAdd(hDevice, handle =>
        {
            var rawPath = NativeUserAndDpiApi.TryGetRawInputDeviceName(handle) ?? $"HANDLE:0x{handle:X}";
            var (pnpId, xhciId, verified) = RawInputDeviceBinder.ResolveToXhci(
                rawPath,
                id => NativeCfgMgrAndUsbApi.WalkAncestorChain(id),
                _knownXhciIds);

            string? xhciName = null;
            if (xhciId is not null && _xhciNamesByInstance.TryGetValue(xhciId, out var knownName))
            {
                xhciName = knownName;
            }

            var (vid, pid) = XhciInstanceIdParser.ParseUsbIds(pnpId ?? rawPath);
            var friendly = vid != 0 ? $"HID Mouse ({vid:X4}:{pid:X4})" : "HID Mouse";

            return new TrackedDevice
            {
                Handle = handle,
                DevicePath = rawPath,
                PnpInstanceId = pnpId,
                FriendlyName = friendly,
                BoundXhciInstanceId = xhciId,
                BoundXhciName = xhciName,
                IsSourceVerified = verified
            };
        });
    }

    public void Dispose()
    {
        if (_disposed)
        {
            return;
        }

        _disposed = true;
        StopMonitoring();
    }
}
