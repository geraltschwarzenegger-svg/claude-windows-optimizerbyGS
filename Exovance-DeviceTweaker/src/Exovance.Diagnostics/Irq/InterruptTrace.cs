using System.Diagnostics;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using Exovance.Core;
using Exovance.Windows;
using Microsoft.Diagnostics.Tracing.Parsers;
using Microsoft.Diagnostics.Tracing.Parsers.Kernel;
using Microsoft.Diagnostics.Tracing.Session;

namespace Exovance.Diagnostics.Irq;

public sealed record InterruptSummary(string Module, string Kind, long Count, double TotalUs, double PeakUs, int PeakCpu);
public sealed record TraceBucket(double? CpuPercent, double MaxIsrUs, double MaxDpcUs);

public sealed record CpuInterruptSlice(int LogicalCpu, long Count, double TotalUs, double MaxUs);

public sealed record DriverInterruptDetail(
    string Module,
    string Kind,
    LatencyMetricSummary Metrics,
    IReadOnlyDictionary<int, CpuInterruptSlice> CpuDistribution);

public sealed record CpuInterruptSummary(
    int LogicalCpu,
    int? PhysicalCoreId,
    LatencyMetricSummary Isr,
    LatencyMetricSummary Dpc);

public sealed record PhysicalCoreInterruptSummary(
    int PhysicalCoreId,
    IReadOnlyList<int> LogicalCpus,
    LatencyMetricSummary Isr,
    LatencyMetricSummary Dpc);

public sealed record InterruptTraceResult(
    DateTimeOffset CapturedAt,
    IReadOnlyList<InterruptSummary> Rows,
    IReadOnlyList<TraceBucket> Seconds,
    int Lost,
    long ProcessedEvents = 0,
    int RealTimeBuffersLost = 0,
    long InvalidSamplesDropped = 0,
    long OutOfWindowSamplesDropped = 0,
    LatencyMetricSummary? OverallIsr = null,
    LatencyMetricSummary? OverallDpc = null,
    IReadOnlyList<DriverInterruptDetail>? DetailedRows = null,
    IReadOnlyDictionary<int, CpuInterruptSummary>? PerCpu = null,
    IReadOnlyList<PhysicalCoreInterruptSummary>? PerPhysicalCore = null,
    IReadOnlyDictionary<string, LatencyMetricSummary>? ByEventKind = null)
{
    public bool HasLoss => Lost > 0 || RealTimeBuffersLost > 0;

    public string Report()
    {
        var sb = new StringBuilder();
        sb.AppendLine(CultureInfo.InvariantCulture,
            $"ETW  {CapturedAt:u}    •    {Seconds.Count} s    •    Processed: {ProcessedEvents:N0}    •    Lost: {Lost} (RT buffers lost: {RealTimeBuffersLost})");
        if (InvalidSamplesDropped > 0 || OutOfWindowSamplesDropped > 0)
        {
            sb.AppendLine(CultureInfo.InvariantCulture,
                $"Filtered samples: invalid={InvalidSamplesDropped}, out-of-window={OutOfWindowSamplesDropped}");
        }
        if (HasLoss)
        {
            sb.AppendLine("Incomplete trace (ETW events or real-time buffers were lost). Repeat the capture before comparing.");
        }

        if (OverallDpc is { Count: > 0 } dpc)
        {
            sb.AppendLine(FormatOverallLine("DPC", dpc));
        }
        if (OverallIsr is { Count: > 0 } isr)
        {
            sb.AppendLine(FormatOverallLine("ISR", isr));
        }

        if (DetailedRows?.Any(d => d.Metrics.IsInsufficientForP999) == true ||
            (OverallDpc is { Count: > 0, IsInsufficientForP999: true }) ||
            (OverallIsr is { Count: > 0, IsInsufficientForP999: true }))
        {
            sb.AppendLine("Warning: sample count < 1,000 in one or more rows — P99.9 is not statistically reliable on small samples (*).");
        }

        if ((OverallDpc?.IsApproximate == true) || (OverallIsr?.IsApproximate == true))
        {
            sb.AppendLine("Note: percentiles marked ~ are computed via a bounded histogram. Resolution starts at 0.05 µs and grows for longer events.");
        }

        sb.AppendLine();
        sb.AppendLine("Module                         Kind        Count    Mean µs     P50 µs     P95 µs     P99 µs   P99.9 µs     Max µs  Peak CPU");
        if (DetailedRows is { Count: > 0 })
        {
            foreach (var d in DetailedRows)
            {
                var m = d.Metrics;
                string approx = m.IsApproximate ? "~" : "";
                sb.AppendLine(CultureInfo.InvariantCulture,
                    $"{d.Module,-30} {d.Kind,-6} {m.Count,10} {Fmt(m.MeanUs),10} {Fmt(m.MedianUs, approx),10} {Fmt(m.P95Us, approx),10} {Fmt(m.P99Us, approx),10} {Fmt(m.P999Us, m.IsInsufficientForP999 ? "*" + approx : approx),10} {Fmt(m.MaxUs),10} {m.PeakCpu?.ToString(CultureInfo.InvariantCulture) ?? "N/A",9}");
            }
        }
        else
        {
            foreach (var row in Rows)
            {
                double mean = row.Count > 0 ? row.TotalUs / row.Count : 0;
                sb.AppendLine(CultureInfo.InvariantCulture,
                    $"{row.Module,-30} {row.Kind,-6} {row.Count,10} {mean,10:F2} {"N/A",10} {"N/A",10} {"N/A",10} {"N/A",10} {row.PeakUs,10:F2} {row.PeakCpu,9}");
            }
        }

        if (Rows.Count == 0)
        {
            sb.AppendLine("No usable interrupt events. Check ETW availability.");
        }

        if (PerCpu is { Count: > 0 })
        {
            sb.AppendLine();
            sb.AppendLine("CPU    Core      DPC Count   DPC P99 µs   DPC Max µs     ISR Count   ISR P99 µs   ISR Max µs");
            foreach (var cpu in PerCpu.Values.OrderBy(c => c.LogicalCpu))
            {
                string coreStr = cpu.PhysicalCoreId.HasValue ? $"#{cpu.PhysicalCoreId.Value}" : "N/A";
                sb.AppendLine(CultureInfo.InvariantCulture,
                    $"CPU {cpu.LogicalCpu,-3} {coreStr,-6} {cpu.Dpc.Count,12} {Fmt(cpu.Dpc.P99Us, cpu.Dpc.IsApproximate ? "~" : ""),12} {Fmt(cpu.Dpc.MaxUs),12} {cpu.Isr.Count,13} {Fmt(cpu.Isr.P99Us, cpu.Isr.IsApproximate ? "~" : ""),12} {Fmt(cpu.Isr.MaxUs),12}");
            }
        }

        sb.AppendLine();
        sb.AppendLine("Unknown = module unavailable. Durations measure kernel ISR/DPC handler elapsed time, NOT total mouse latency or full game Input Lag.");
        return sb.ToString();
    }

    private static string FormatOverallLine(string label, LatencyMetricSummary m)
    {
        string approx = m.IsApproximate ? "~" : "";
        return string.Create(CultureInfo.InvariantCulture,
            $"{label,-4} Total: {m.Count:N0} events  |  Sum {m.TotalUs / 1000.0:F2} ms  |  Mean {Fmt(m.MeanUs)} µs  |  P50 {Fmt(m.MedianUs, approx)}  |  P95 {Fmt(m.P95Us, approx)}  |  P99 {Fmt(m.P99Us, approx)}  |  P99.9 {Fmt(m.P999Us, m.IsInsufficientForP999 ? "*" + approx : approx)}  |  Max {Fmt(m.MaxUs)} µs (CPU {m.PeakCpu?.ToString(CultureInfo.InvariantCulture) ?? "N/A"})");
    }

    private static string Fmt(double? val, string prefix = "") =>
        val.HasValue ? prefix + val.Value.ToString("F2", CultureInfo.InvariantCulture) : "N/A";
}

// One consumer, bounded memory, no retained stacks, paths, PIDs or absolute addresses in reports.
public sealed class InterruptAccumulator
{
    private readonly Dictionary<(string Module, string Kind), DriverCounter> _rows = [];
    private readonly Dictionary<int, CpuCounter> _perCpu = [];
    private readonly Dictionary<string, StreamingLatencyHistogram> _byEventKind = new(StringComparer.Ordinal);
    private readonly StreamingLatencyHistogram _overallIsr = new();
    private readonly StreamingLatencyHistogram _overallDpc = new();
    private readonly MutableSecondBucket[] _seconds;

    private long _processedEvents;
    private long _invalidSamplesDropped;
    private long _outOfWindowSamplesDropped;

    private struct MutableSecondBucket
    {
        internal double MaxIsrUs;
        internal double MaxDpcUs;
    }

    private sealed class CpuSliceCounter
    {
        internal long Count;
        internal double TotalUs;
        internal double MaxUs;
    }

    private sealed class DriverCounter
    {
        internal readonly StreamingLatencyHistogram Histogram = new();
        internal readonly Dictionary<int, CpuSliceCounter> PerCpu = [];
    }

    private sealed class CpuCounter
    {
        internal readonly StreamingLatencyHistogram Isr = new();
        internal readonly StreamingLatencyHistogram Dpc = new();
    }

    public InterruptAccumulator(int seconds)
    {
        ArgumentOutOfRangeException.ThrowIfLessThan(seconds, 1);
        _seconds = new MutableSecondBucket[seconds];
    }

    public void Add(string module, bool dpc, double us, int cpu, int second) =>
        Add(module, dpc, dpc ? "DPC" : "ISR", us, cpu, second);

    public void Add(string module, bool dpc, string eventKind, double us, int cpu, int second)
    {
        if (!double.IsFinite(us) || us < 0 || cpu < 0)
        {
            _invalidSamplesDropped++;
            return;
        }

        if (second < 0 || second >= _seconds.Length)
        {
            _outOfWindowSamplesDropped++;
            return;
        }

        string safeModule = string.IsNullOrWhiteSpace(module) ? "Unknown" : module;
        string kind = dpc ? "DPC" : "ISR";
        string subKind = string.IsNullOrWhiteSpace(eventKind) ? kind : eventKind;

        _processedEvents++;

        var key = (safeModule, kind);
        if (!_rows.TryGetValue(key, out var item))
        {
            _rows[key] = item = new DriverCounter();
        }
        item.Histogram.Record(us, cpu);

        if (!item.PerCpu.TryGetValue(cpu, out var cpuSlice))
        {
            item.PerCpu[cpu] = cpuSlice = new CpuSliceCounter();
        }
        cpuSlice.Count++;
        cpuSlice.TotalUs += us;
        if (cpuSlice.Count == 1 || us > cpuSlice.MaxUs)
        {
            cpuSlice.MaxUs = us;
        }

        if (!_perCpu.TryGetValue(cpu, out var cpuCounter))
        {
            _perCpu[cpu] = cpuCounter = new CpuCounter();
        }
        if (dpc)
        {
            cpuCounter.Dpc.Record(us, cpu);
            _overallDpc.Record(us, cpu);
            if (us > _seconds[second].MaxDpcUs) _seconds[second].MaxDpcUs = us;
        }
        else
        {
            cpuCounter.Isr.Record(us, cpu);
            _overallIsr.Record(us, cpu);
            if (us > _seconds[second].MaxIsrUs) _seconds[second].MaxIsrUs = us;
        }

        if (!_byEventKind.TryGetValue(subKind, out var kindHist))
        {
            _byEventKind[subKind] = kindHist = new StreamingLatencyHistogram();
        }
        kindHist.Record(us, cpu);
    }

    public InterruptTraceResult Finish(
        DateTimeOffset started,
        int lost,
        IReadOnlyList<double?> cpu,
        CpuTopologySnapshot? topology = null,
        int realTimeBuffersLost = 0)
    {
        ArgumentNullException.ThrowIfNull(cpu);

        var detailed = new List<DriverInterruptDetail>(_rows.Count);
        var legacyRows = new List<InterruptSummary>(_rows.Count);

        foreach (var (key, value) in _rows)
        {
            var metrics = value.Histogram.Summarize();
            var cpuDist = value.PerCpu.ToDictionary(
                kv => kv.Key,
                kv => new CpuInterruptSlice(kv.Key, kv.Value.Count, kv.Value.TotalUs, kv.Value.MaxUs));

            detailed.Add(new DriverInterruptDetail(key.Module, key.Kind, metrics, cpuDist));
            legacyRows.Add(new InterruptSummary(
                key.Module,
                key.Kind,
                metrics.Count,
                metrics.TotalUs,
                metrics.MaxUs ?? 0,
                metrics.PeakCpu ?? 0));
        }

        detailed.Sort((a, b) => (b.Metrics.MaxUs ?? 0).CompareTo(a.Metrics.MaxUs ?? 0));
        legacyRows.Sort((a, b) => b.PeakUs.CompareTo(a.PeakUs));

        var physByCpu = topology?.LogicalCpus.ToDictionary(c => c.GlobalIndex, c => c.PhysicalCoreId);
        var perCpuSummary = new Dictionary<int, CpuInterruptSummary>(_perCpu.Count);
        foreach (var (logicalCpu, counter) in _perCpu)
        {
            int? phys = physByCpu is not null && physByCpu.TryGetValue(logicalCpu, out int p) ? p : null;
            perCpuSummary[logicalCpu] = new CpuInterruptSummary(
                logicalCpu,
                phys,
                counter.Isr.Summarize(),
                counter.Dpc.Summarize());
        }

        IReadOnlyList<PhysicalCoreInterruptSummary>? perPhysicalCore = null;
        if (topology is not null && _perCpu.Count > 0)
        {
            var coreList = new List<PhysicalCoreInterruptSummary>();
            foreach (var group in topology.LogicalCpus.GroupBy(c => c.PhysicalCoreId).OrderBy(g => g.Key))
            {
                var isrAgg = new StreamingLatencyHistogram();
                var dpcAgg = new StreamingLatencyHistogram();
                var logicalList = new List<int>();
                foreach (var lp in group.OrderBy(c => c.GlobalIndex))
                {
                    logicalList.Add(lp.GlobalIndex);
                    if (_perCpu.TryGetValue(lp.GlobalIndex, out var cc))
                    {
                        isrAgg.MergeFrom(cc.Isr);
                        dpcAgg.MergeFrom(cc.Dpc);
                    }
                }

                if (isrAgg.Count > 0 || dpcAgg.Count > 0)
                {
                    coreList.Add(new PhysicalCoreInterruptSummary(
                        group.Key,
                        logicalList,
                        isrAgg.Summarize(),
                        dpcAgg.Summarize()));
                }
            }
            perPhysicalCore = coreList;
        }

        var byKind = _byEventKind.ToDictionary(kv => kv.Key, kv => kv.Value.Summarize(), StringComparer.Ordinal);
        var seconds = new TraceBucket[_seconds.Length];
        for (int i = 0; i < _seconds.Length; i++)
        {
            seconds[i] = new TraceBucket(cpu.ElementAtOrDefault(i), _seconds[i].MaxIsrUs, _seconds[i].MaxDpcUs);
        }

        return new InterruptTraceResult(
            started,
            legacyRows,
            seconds,
            lost,
            _processedEvents,
            realTimeBuffersLost,
            _invalidSamplesDropped,
            _outOfWindowSamplesDropped,
            _overallIsr.Summarize(),
            _overallDpc.Summarize(),
            detailed,
            perCpuSummary,
            perPhysicalCore,
            byKind);
    }
}

public static partial class InterruptTrace
{
    public const int Duration = 10;

    [LibraryImport("kernel32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool GetSystemTimes(out ulong idle, out ulong kernel, out ulong user);

    [LibraryImport("advapi32.dll", EntryPoint = "ControlTraceW", StringMarshalling = StringMarshalling.Utf16)]
    private static unsafe partial uint ControlTrace(ulong handle, string name, byte* properties, uint operation);

    private readonly record struct StopSessionStats(uint ErrorCode, int EventsLost, int RealTimeBuffersLost);

    // TraceEventSession.Stop also resets the system-wide profiling interval.
    // Stop only our named session via ControlTraceW and read final lost counters directly from EVENT_TRACE_PROPERTIES.
    // x64 EVENT_TRACE_PROPERTIES layout (120 bytes):
    //   0: Wnode.BufferSize, 88: EventsLost, 92: BuffersWritten, 96: LogBuffersLost, 100: RealTimeBuffersLost,
    //   112: LogFileNameOffset, 116: LoggerNameOffset.
    private static unsafe StopSessionStats StopOwnedSession(string name, bool throwOnError)
    {
        if (!Environment.Is64BitProcess)
        {
            throw new PlatformNotSupportedException("ETW session control requires a 64-bit Windows process.");
        }

        byte* properties = stackalloc byte[8192];
        new Span<byte>(properties, 8192).Clear();
        *(uint*)properties = 8192;
        *(uint*)(properties + 116) = 120;
        *(uint*)(properties + 112) = 4096;
        uint error = ControlTrace(0, name, properties, 1);
        var (eventsLost, rtBuffersLost) = ReadLossCounters(new ReadOnlySpan<byte>(properties, 120));
        if (throwOnError && error is not (0 or 4201 or 234))
        {
            throw new System.ComponentModel.Win32Exception((int)error);
        }

        return new StopSessionStats(error, eventsLost, rtBuffersLost);
    }

    // EVENT_TRACE_PROPERTIES (evntrace.h). Buffer loss is not a count of events.
    public static (int Events, int RealTimeBuffers) ReadLossCounters(ReadOnlySpan<byte> properties)
    {
        if (properties.Length < 120) throw new ArgumentException("Truncated ETW properties.", nameof(properties));
        return ((int)Math.Min(BitConverter.ToUInt32(properties[88..]), int.MaxValue),
            (int)Math.Min(BitConverter.ToUInt32(properties[100..]), int.MaxValue));
    }

    private static (ulong Idle, ulong Total)? ReadCpu() =>
        GetSystemTimes(out ulong idle, out ulong kernel, out ulong user) ? (idle, kernel + user) : null;

    // Use a unique real-time session. Never attach to or replace another profiler.
    public static InterruptTraceResult Capture(CancellationToken token, CpuTopologySnapshot? topology = null)
    {
        token.ThrowIfCancellationRequested();
        string name = $"Exovance-{Guid.NewGuid():N}";
        var session = new TraceEventSession(name, TraceEventSessionOptions.NoRestartOnCreate) { StopOnDispose = false };
        int stopOnce = 0;
        bool sessionStarted = false;
        bool disposeDeferred = false;

        StopSessionStats StopOnce(bool throwOnError)
        {
            if (Interlocked.Exchange(ref stopOnce, 1) != 0)
            {
                return default;
            }
            return StopOwnedSession(name, throwOnError);
        }

        try
        {
            var preSeeded = NativeKernelModules.EnumerateLoadedDrivers();
            session.EnableKernelProvider(KernelTraceEventParser.Keywords.Interrupt |
                KernelTraceEventParser.Keywords.DeferedProcedureCalls | KernelTraceEventParser.Keywords.ImageLoad);
            sessionStarted = true;
            return Consume(session, StopOnce, preSeeded, topology, token, out disposeDeferred);
        }
        finally
        {
            if (sessionStarted)
            {
                try { StopOnce(throwOnError: false); } catch { /* Best-effort cleanup; never mask original exception. */ }
            }

            if (!disposeDeferred)
            {
                session.Dispose();
            }
        }
    }

    private static InterruptTraceResult Consume(
        TraceEventSession session,
        Func<bool, StopSessionStats> stop,
        IReadOnlyList<KernelModuleRange> preSeededModules,
        CpuTopologySnapshot? topology,
        CancellationToken token,
        out bool disposeDeferred)
    {
        disposeDeferred = false;
        var source = session.Source;
        var rows = new InterruptAccumulator(Duration);
        var resolver = new KernelModuleResolver(preSeededModules);

        int stoppedFlag = 0;
        double? firstRelativeMs = null;

        int ResolveBucket(double relativeMs)
        {
            if (!double.IsFinite(relativeMs)) return -1;
            firstRelativeMs ??= relativeMs;
            double deltaSec = (relativeMs - firstRelativeMs.Value) / 1000.0;
            if (deltaSec < 0) return 0;
            int sec = (int)Math.Floor(deltaSec);
            // Tiny buffer-flush overshoot (e.g. 10.05s) clamps cleanly into the final second.
            if (sec == Duration && deltaSec < Duration + 0.25) return Duration - 1;
            return sec;
        }

        var kernel = source.Kernel;
        kernel.ImageLoadGroup += e =>
        {
            if (Volatile.Read(ref stoppedFlag) != 0 || e.ImageBase <= long.MaxValue || e.ImageSize <= 0) return;
            resolver.AddOrUpdate(e.ImageBase, (ulong)e.ImageSize, e.FileName);
        };
        kernel.ImageUnload += e =>
        {
            if (Volatile.Read(ref stoppedFlag) != 0) return;
            resolver.Remove(e.ImageBase);
        };

        var start = DateTimeOffset.UtcNow;
        kernel.PerfInfoISR += e =>
        {
            if (Volatile.Read(ref stoppedFlag) != 0) return;
            rows.Add(resolver.Resolve(e.Routine), dpc: false, "ISR", e.ElapsedTimeMSec * 1000.0, e.ProcessorNumber, ResolveBucket(e.TimeStampRelativeMSec));
        };
        kernel.PerfInfoDPC += e =>
        {
            if (Volatile.Read(ref stoppedFlag) != 0) return;
            rows.Add(resolver.Resolve(e.Routine), dpc: true, "DPC", e.ElapsedTimeMSec * 1000.0, e.ProcessorNumber, ResolveBucket(e.TimeStampRelativeMSec));
        };
        kernel.PerfInfoTimerDPC += e =>
        {
            if (Volatile.Read(ref stoppedFlag) != 0) return;
            rows.Add(resolver.Resolve(e.Routine), dpc: true, "TimerDPC", e.ElapsedTimeMSec * 1000.0, e.ProcessorNumber, ResolveBucket(e.TimeStampRelativeMSec));
        };
        kernel.PerfInfoThreadedDPC += e =>
        {
            if (Volatile.Read(ref stoppedFlag) != 0) return;
            rows.Add(resolver.Resolve(e.Routine), dpc: true, "ThreadedDPC", e.ElapsedTimeMSec * 1000.0, e.ProcessorNumber, ResolveBucket(e.TimeStampRelativeMSec));
        };

        var cpu = new double?[Duration];
        var previous = ReadCpu();
        var timer = Stopwatch.StartNew();
        var reader = Task.Factory.StartNew(() => source.Process(), CancellationToken.None,
            TaskCreationOptions.LongRunning, TaskScheduler.Default);

        int preStopLost = 0;
        StopSessionStats stopStats = default;
        bool incomplete = false;
        Exception? readerError = null;
        try
        {
            for (int i = 0; i < Duration; i++)
            {
                if (token.WaitHandle.WaitOne(Math.Max(0, (i + 1) * 1000 - (int)timer.ElapsedMilliseconds))) break;
                if (reader.IsCompleted) { incomplete = true; break; }
                var next = ReadCpu();
                if (previous is { } a && next is { } b && b.Total > a.Total && b.Idle >= a.Idle)
                    cpu[i] = Math.Clamp(100d - 100d * (b.Idle - a.Idle) / (b.Total - a.Total), 0, 100);
                previous = next;
            }
            if (!token.IsCancellationRequested)
            {
                try { preStopLost = session.EventsLost; } catch { /* Final stats are read from ControlTraceW(STOP). */ }
            }
        }
        finally
        {
            // Stop only this session, then drain final buffers before reading counters.
            try
            {
                stopStats = stop(!token.IsCancellationRequested);
            }
            finally
            {
                if (token.IsCancellationRequested)
                {
                    Volatile.Write(ref stoppedFlag, 1);
                    try { source.StopProcessing(); } catch { }
                }

                if (!reader.IsCompleted && !reader.Wait(TimeSpan.FromSeconds(3), CancellationToken.None))
                {
                    incomplete = true;
                    Volatile.Write(ref stoppedFlag, 1);
                    try { source.StopProcessing(); } catch { }
                }

                if (!reader.Wait(TimeSpan.FromSeconds(2), CancellationToken.None))
                {
                    Volatile.Write(ref stoppedFlag, 1);
                    incomplete = true;
                    disposeDeferred = true;
                    _ = reader.ContinueWith(_ =>
                    {
                        try { session.Dispose(); } catch { }
                    }, TaskScheduler.Default);
                }
                else if (reader.IsFaulted)
                {
                    readerError = reader.Exception?.GetBaseException();
                }
            }
        }

        token.ThrowIfCancellationRequested();
        if (readerError is not null) throw readerError;
        if (incomplete) throw new InvalidOperationException("The ETW session stopped early.");

        int finalEventsLost = Math.Max(Math.Max(preStopLost, stopStats.EventsLost), source.EventsLost);
        return rows.Finish(start, finalEventsLost, cpu, topology, stopStats.RealTimeBuffersLost);
    }

    private sealed class KernelModuleResolver
    {
        private const int MaxCacheEntries = 16_384;
        private readonly Dictionary<ulong, (ulong Size, string Name)> _images = [];
        private readonly Dictionary<ulong, string> _cache = [];
        private (ulong Base, ulong Size, string Name)[] _sorted = [];
        private bool _dirty;

        public KernelModuleResolver(IReadOnlyList<KernelModuleRange> seed)
        {
            foreach (var m in seed)
            {
                if (m.Size > 0 && !string.IsNullOrWhiteSpace(m.FileName))
                {
                    _images[m.BaseAddress] = (m.Size, m.FileName);
                }
            }
            _dirty = _images.Count > 0;
        }

        public void AddOrUpdate(ulong imageBase, ulong imageSize, string? fileName)
        {
            string safe = string.IsNullOrWhiteSpace(fileName) ? "Unknown" : Path.GetFileName(fileName);
            if (string.IsNullOrWhiteSpace(safe)) safe = "Unknown";
            _images[imageBase] = (imageSize, safe);
            _dirty = true;
            _cache.Clear();
        }

        public void Remove(ulong imageBase)
        {
            if (_images.Remove(imageBase))
            {
                _dirty = true;
                _cache.Clear();
            }
        }

        public string Resolve(ulong routine)
        {
            if (routine == 0) return "Unknown";
            if (_cache.TryGetValue(routine, out var cached)) return cached;

            if (_dirty)
            {
                _sorted = _images
                    .Select(kv => (kv.Key, kv.Value.Size, kv.Value.Name))
                    .OrderBy(x => x.Key)
                    .ToArray();
                _dirty = false;
            }

            string found = "Unknown";
            int lo = 0, hi = _sorted.Length - 1;
            while (lo <= hi)
            {
                int mid = lo + ((hi - lo) >> 1);
                var entry = _sorted[mid];
                if (routine < entry.Base)
                {
                    hi = mid - 1;
                }
                else if (routine - entry.Base >= entry.Size)
                {
                    lo = mid + 1;
                }
                else
                {
                    found = entry.Name;
                    break;
                }
            }

            if (_cache.Count >= MaxCacheEntries)
            {
                _cache.Clear();
            }
            _cache[routine] = found;
            return found;
        }
    }
}
