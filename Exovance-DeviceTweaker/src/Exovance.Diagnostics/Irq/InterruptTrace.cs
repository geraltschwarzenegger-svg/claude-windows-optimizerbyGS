using System.Diagnostics;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Diagnostics.Tracing.Parsers;
using Microsoft.Diagnostics.Tracing.Parsers.Kernel;
using Microsoft.Diagnostics.Tracing.Session;

namespace Exovance.Diagnostics.Irq;

public sealed record InterruptSummary(string Module, string Kind, long Count, double TotalUs, double PeakUs, int PeakCpu);
public sealed record TraceBucket(double? CpuPercent, double MaxIsrUs, double MaxDpcUs);

public sealed record InterruptTraceResult(DateTimeOffset CapturedAt, IReadOnlyList<InterruptSummary> Rows,
    IReadOnlyList<TraceBucket> Seconds, int Lost)
{
    public string Report()
    {
        var sb = new StringBuilder();
        sb.AppendLine(CultureInfo.InvariantCulture, $"ETW  {CapturedAt:u}    •    {Seconds.Count} s    •    Lost: {Lost}");
        if (Lost != 0) sb.AppendLine("Incomplete trace. Repeat the capture before comparing.");
        sb.AppendLine("Module                         Kind        Count     Max µs      Mean µs    Peak CPU");
        foreach (var row in Rows)
            sb.AppendLine(CultureInfo.InvariantCulture, $"{row.Module,-30} {row.Kind,-6} {row.Count,10} {row.PeakUs,11:F2} {row.TotalUs / row.Count,12:F2} {row.PeakCpu,9}");
        if (Rows.Count == 0) sb.AppendLine("No usable interrupt events. Check ETW availability.");
        sb.AppendLine("Unknown = module unavailable. Durations are elapsed time, not input latency.");
        return sb.ToString();
    }
}

// One consumer, no retained stacks, paths, PIDs or absolute addresses in reports.
public sealed class InterruptAccumulator
{
    private readonly Dictionary<(string Module, string Kind), Counter> _rows = [];
    private readonly TraceBucket[] _seconds;
    private sealed class Counter
    {
        internal long Count;
        internal double Total;
        internal double Peak;
        internal int Cpu;
    }

    public InterruptAccumulator(int seconds)
    {
        ArgumentOutOfRangeException.ThrowIfLessThan(seconds, 1);
        _seconds = Enumerable.Range(0, seconds).Select(_ => new TraceBucket(null, 0, 0)).ToArray();
    }

    public void Add(string module, bool dpc, double us, int cpu, int second)
    {
        if (!double.IsFinite(us) || us < 0 || second < 0 || second >= _seconds.Length) return;
        var key = (module, dpc ? "DPC" : "ISR");
        if (!_rows.TryGetValue(key, out var item)) _rows[key] = item = new Counter();
        item.Count++;
        item.Total += us;
        if (item.Count == 1 || us > item.Peak) { item.Peak = us; item.Cpu = cpu; }
        var b = _seconds[second];
        if (dpc && us > b.MaxDpcUs) _seconds[second] = b with { MaxDpcUs = us };
        if (!dpc && us > b.MaxIsrUs) _seconds[second] = b with { MaxIsrUs = us };
    }

    public InterruptTraceResult Finish(DateTimeOffset started, int lost, IReadOnlyList<double?> cpu)
    {
        var rows = _rows.Select(e => new InterruptSummary(e.Key.Module, e.Key.Kind,
            e.Value.Count, e.Value.Total, e.Value.Peak, e.Value.Cpu)).OrderByDescending(r => r.PeakUs).ToArray();
        return new(started, rows, _seconds.Select((b, i) => b with { CpuPercent = cpu.ElementAtOrDefault(i) }).ToArray(), lost);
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

    // TraceEventSession.Stop also resets the system-wide profiling interval.
    // Stop only our named session via ControlTraceW. EVENT_TRACE_PROPERTIES
    // is 120 bytes on x64, followed by space for logger and file names.
    private static unsafe void StopOwnedSession(string name)
    {
        byte* properties = stackalloc byte[8192];
        new Span<byte>(properties, 8192).Clear();
        *(uint*)properties = 8192;
        *(uint*)(properties + 116) = 120;
        *(uint*)(properties + 112) = 4096;
        uint error = ControlTrace(0, name, properties, 1);
        if (error is not (0 or 4201 or 234)) throw new System.ComponentModel.Win32Exception((int)error);
    }

    private static (ulong Idle, ulong Total)? ReadCpu() =>
        GetSystemTimes(out ulong idle, out ulong kernel, out ulong user) ? (idle, kernel + user) : null;

    // Use a unique real-time session. Never attach to or replace another profiler.
    public static InterruptTraceResult Capture(CancellationToken token)
    {
        token.ThrowIfCancellationRequested();
        string name = $"Exovance-{Guid.NewGuid():N}";
        using var session = new TraceEventSession(name, TraceEventSessionOptions.NoRestartOnCreate) { StopOnDispose = false };
        bool stopped = false;
        try
        {
            session.EnableKernelProvider(KernelTraceEventParser.Keywords.Interrupt |
                KernelTraceEventParser.Keywords.DeferedProcedureCalls | KernelTraceEventParser.Keywords.ImageLoad);
            return Consume(session, () => { StopOwnedSession(name); stopped = true; }, token);
        }
        finally
        {
            if (!stopped) StopOwnedSession(name);
        }
    }

    private static InterruptTraceResult Consume(TraceEventSession session, Action stop, CancellationToken token)
    {
        var source = session.Source;
        var rows = new InterruptAccumulator(Duration);
        var images = new Dictionary<ulong, (ulong Size, string Name)>();
        var cache = new Dictionary<ulong, string>();
        void Map(ImageLoadTraceData e)
        {
            if (e.ImageBase <= long.MaxValue || e.ImageSize <= 0) return;
            images[e.ImageBase] = ((ulong)e.ImageSize, Path.GetFileName(e.FileName) ?? "Unknown");
            cache.Clear();
        }
        string Module(ulong routine)
        {
            if (routine == 0) return "Unknown";
            if (cache.TryGetValue(routine, out var name)) return name;
            foreach (var image in images)
                if (routine >= image.Key && routine - image.Key < image.Value.Size)
                    return cache[routine] = image.Value.Name;
            return cache[routine] = "Unknown";
        }

        var kernel = source.Kernel;
        kernel.ImageLoadGroup += Map;
        kernel.ImageUnload += e => { if (images.Remove(e.ImageBase)) cache.Clear(); };
        var start = DateTimeOffset.UtcNow;
        int Bucket(DateTime stamp) => (int)Math.Floor((stamp.ToUniversalTime() - start.UtcDateTime).TotalSeconds);
        kernel.PerfInfoISR += e => rows.Add(Module(e.Routine), false, e.ElapsedTimeMSec * 1000, e.ProcessorNumber, Bucket(e.TimeStamp));
        void Dpc(DPCTraceData e) => rows.Add(Module(e.Routine), true, e.ElapsedTimeMSec * 1000, e.ProcessorNumber, Bucket(e.TimeStamp));
        kernel.PerfInfoDPC += Dpc;
        kernel.PerfInfoTimerDPC += Dpc;
        kernel.PerfInfoThreadedDPC += Dpc;
        var cpu = new double?[Duration];
        var previous = ReadCpu();
        var timer = Stopwatch.StartNew();
        var reader = Task.Factory.StartNew(() => source.Process(), CancellationToken.None,
            TaskCreationOptions.LongRunning, TaskScheduler.Default);
        int lost;
        bool incomplete = false;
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
            lost = session.EventsLost;
        }
        finally
        {
            // Stop only this session, then drain the last buffers before reading counters.
            try { stop(); }
            finally
            {
                if (!reader.IsCompleted && !reader.Wait(TimeSpan.FromSeconds(3), CancellationToken.None)) source.StopProcessing();
                if (!reader.Wait(TimeSpan.FromSeconds(2), CancellationToken.None)) incomplete = true;
                else reader.GetAwaiter().GetResult();
            }
        }
        token.ThrowIfCancellationRequested();
        if (incomplete) throw new InvalidOperationException("The ETW session stopped early.");
        return rows.Finish(start, lost, cpu);
    }
}
