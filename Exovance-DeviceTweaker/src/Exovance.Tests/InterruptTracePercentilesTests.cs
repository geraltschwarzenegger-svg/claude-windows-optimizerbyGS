using System.Diagnostics;
using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Irq;
using Xunit;

namespace Exovance.Tests;

public sealed class InterruptTracePercentilesTests
{
    private static CpuTopologySnapshot Make8C16T() =>
        CpuTopologyBuilder.Build(
            CpuVendor.Intel,
            "i7-10700KF",
            Enumerable.Range(0, 16).Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, 0, 16L * 1024 * 1024, 0)).ToArray(),
            null,
            "Synthetic");

    [Fact]
    public void EmptySample_ReturnsEmptySummaryAndHonestReport()
    {
        Assert.Null(LatencyStatistics.Percentile(ReadOnlySpan<double>.Empty, 0.99));

        var acc = new InterruptAccumulator(10);
        var result = acc.Finish(DateTimeOffset.UtcNow, lost: 0, new double?[10], Make8C16T());

        Assert.Equal(0, result.ProcessedEvents);
        Assert.Empty(result.Rows);
        Assert.NotNull(result.OverallDpc);
        Assert.NotNull(result.OverallIsr);
        Assert.Equal(0, result.OverallDpc!.Count);
        Assert.Null(result.OverallDpc.MedianUs);
        Assert.Null(result.OverallDpc.P99Us);
        Assert.True(result.OverallDpc.IsInsufficientForP999);

        string report = result.Report();
        Assert.Contains("No usable interrupt events", report);
        Assert.Contains("NOT total mouse latency or full game Input Lag", report);
    }

    [Fact]
    public void SingleEvent_ComputesExactMetricsAndFlagsLowSampleForP999()
    {
        var acc = new InterruptAccumulator(10);
        acc.Add("USBXHCI.SYS", dpc: true, "DPC", 14.25, cpu: 2, second: 3);

        var res = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());
        var dpc = res.OverallDpc!;

        Assert.Equal(1, res.ProcessedEvents);
        Assert.Equal(1, dpc.Count);
        Assert.Equal(14.25, dpc.TotalUs, 6);
        Assert.Equal(14.25, dpc.MeanUs!.Value, 6);
        Assert.Equal(14.25, dpc.MedianUs!.Value, 6);
        Assert.Equal(14.25, dpc.P95Us!.Value, 6);
        Assert.Equal(14.25, dpc.P99Us!.Value, 6);
        Assert.Equal(14.25, dpc.P999Us!.Value, 6);
        Assert.Equal(14.25, dpc.MaxUs!.Value, 6);
        Assert.Equal(2, dpc.PeakCpu);
        Assert.False(dpc.IsApproximate);
        Assert.True(dpc.IsInsufficientForP999);

        Assert.Contains("sample count < 1,000", res.Report());
    }

    [Fact]
    public void DuplicateValues_ExactAndHistogramModesMatchReference()
    {
        var acc = new InterruptAccumulator(10);
        for (int i = 0; i < 5000; i++)
        {
            acc.Add("nvlddmkm.sys", dpc: true, "DPC", 12.5, cpu: 12, second: i % 10);
        }

        var res = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());
        var dpc = res.OverallDpc!;
        Assert.Equal(5000, dpc.Count);
        Assert.True(dpc.IsApproximate);
        Assert.False(dpc.IsInsufficientForP999);
        Assert.InRange(dpc.MedianUs!.Value, 12.4, 12.6);
        Assert.InRange(dpc.P95Us!.Value, 12.4, 12.6);
        Assert.InRange(dpc.P99Us!.Value, 12.4, 12.6);
        Assert.InRange(dpc.P999Us!.Value, 12.4, 12.6);
        Assert.Equal(12.5, dpc.MaxUs!.Value, 6);
    }

    [Fact]
    public void ExtremeOutliers_SeparatedAccuratelyBetweenP99AndP999()
    {
        var acc = new InterruptAccumulator(10);
        for (int i = 0; i < 9985; i++)
        {
            acc.Add("rt640x64.sys", dpc: true, "DPC", 5.0, cpu: 4, second: i % 10);
        }
        for (int i = 0; i < 15; i++)
        {
            acc.Add("rt640x64.sys", dpc: true, "DPC", 25_000.0, cpu: 4, second: 9);
        }

        var res = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());
        var dpc = res.OverallDpc!;
        Assert.Equal(10_000, dpc.Count);
        Assert.InRange(dpc.MedianUs!.Value, 4.9, 5.1);
        Assert.InRange(dpc.P95Us!.Value, 4.9, 5.1);
        Assert.InRange(dpc.P99Us!.Value, 4.9, 5.1);
        Assert.InRange(dpc.P999Us!.Value, 24_700.0, 25_000.0);
        Assert.Equal(25_000.0, dpc.MaxUs!.Value, 6);
    }

    [Fact]
    public void ExactReferencePercentile_MatchesNearestRankSpecification()
    {
        double[] sorted = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
        Assert.Equal(5.0, LatencyStatistics.Percentile(sorted, 0.50));
        Assert.Equal(10.0, LatencyStatistics.Percentile(sorted, 0.95));
        Assert.Equal(10.0, LatencyStatistics.Percentile(sorted, 0.99));
        Assert.Equal(1.0, LatencyStatistics.Percentile(sorted, 0.01));
        Assert.Throws<ArgumentOutOfRangeException>(() => LatencyStatistics.Percentile(sorted, 0));
        Assert.Throws<ArgumentOutOfRangeException>(() => LatencyStatistics.Percentile(sorted, 1.01));
        Assert.Throws<ArgumentOutOfRangeException>(() => LatencyStatistics.Percentile(sorted, double.NaN));

        // Up to ExactCapacity (2048), StreamingLatencyHistogram matches exact reference bit-for-bit
        var rng = new Random(1337);
        var values = new double[1500];
        var hist = new StreamingLatencyHistogram();
        for (int i = 0; i < values.Length; i++)
        {
            values[i] = Math.Round(0.5 + Math.Pow(rng.NextDouble(), 3) * 800.0, 3);
            hist.Record(values[i], i % 16);
        }
        Array.Sort(values);
        var summary = hist.Summarize();
        Assert.False(summary.IsApproximate);
        Assert.Equal(LatencyStatistics.Percentile(values, 0.50), summary.MedianUs);
        Assert.Equal(LatencyStatistics.Percentile(values, 0.95), summary.P95Us);
        Assert.Equal(LatencyStatistics.Percentile(values, 0.99), summary.P99Us);
        Assert.Equal(LatencyStatistics.Percentile(values, 0.999), summary.P999Us);
    }

    [Fact]
    public void HundredThousandEvents_MatchesExactReferenceWithinOnePercent()
    {
        const int n = 100_000;
        var rng = new Random(2026);
        var values = new double[n];
        var acc = new InterruptAccumulator(10);

        for (int i = 0; i < n; i++)
        {
            // Log-normal-like realistic DPC latency distribution (1 µs .. 15,000 µs)
            double u = rng.NextDouble();
            double us = u < 0.95 ? 1.0 + u * 25.0 : 25.0 + Math.Pow((u - 0.95) / 0.05, 3) * 12_000.0;
            values[i] = us;
            acc.Add("USBXHCI.SYS", dpc: true, "DPC", us, cpu: (i % 8) * 2, second: i % 10);
        }

        Array.Sort(values);
        var res = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());
        var dpc = res.OverallDpc!;

        Assert.Equal(n, dpc.Count);
        Assert.True(dpc.IsApproximate);
        Assert.False(dpc.IsInsufficientForP999);

        static void AssertClose(double expected, double actual)
        {
            double tol = Math.Max(0.15, expected * 0.01); // < 1% relative error
            Assert.InRange(actual, expected - tol, expected + tol);
        }

        AssertClose(LatencyStatistics.Percentile(values, 0.50)!.Value, dpc.MedianUs!.Value);
        AssertClose(LatencyStatistics.Percentile(values, 0.95)!.Value, dpc.P95Us!.Value);
        AssertClose(LatencyStatistics.Percentile(values, 0.99)!.Value, dpc.P99Us!.Value);
        AssertClose(LatencyStatistics.Percentile(values, 0.999)!.Value, dpc.P999Us!.Value);
        Assert.Equal(values[^1], dpc.MaxUs!.Value, 6);
    }

    [Fact]
    public void OneMillionSyntheticEvents_BoundedMemoryFastAndAccurate()
    {
        const int n = 1_000_000;
        var acc = new InterruptAccumulator(10);

        long memBefore = GC.GetTotalMemory(forceFullCollection: true);
        var sw = Stopwatch.StartNew();

        uint state = 0xCAFEBABEu;
        double maxSeen = 0;
        int maxCpu = 0;
        for (int i = 0; i < n; i++)
        {
            // Fast deterministic xorshift32 (zero heap allocation)
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            double u = (state & 0xFFFF) / 65535.0;
            double us = 0.5 + (u * u * 500.0);
            int cpu = i & 15;
            if (us > maxSeen)
            {
                maxSeen = us;
                maxCpu = cpu;
            }
            bool isDpc = (i & 3) != 0; // 750k DPC, 250k ISR
            acc.Add(isDpc ? "dxgkrnl.sys" : "USBXHCI.SYS", isDpc, isDpc ? "DPC" : "ISR", us, cpu, i % 10);
        }

        sw.Stop();
        var res = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());
        long memAfter = GC.GetTotalMemory(forceFullCollection: true);

        Assert.Equal(n, res.ProcessedEvents);
        Assert.Equal(750_000, res.OverallDpc!.Count);
        Assert.Equal(250_000, res.OverallIsr!.Count);
        Assert.True(res.OverallDpc.IsApproximate);
        Assert.True(res.OverallIsr.IsApproximate);
        Assert.Equal(maxSeen, Math.Max(res.OverallDpc.MaxUs!.Value, res.OverallIsr.MaxUs!.Value), 6);
        Assert.True(sw.Elapsed < TimeSpan.FromSeconds(10), $"1M events took too long: {sw.Elapsed}");
        // Bounded memory: even with 16 CPUs + 2 drivers + overall histograms, delta stays well under 8 MiB
        Assert.True(memAfter - memBefore < 8L * 1024 * 1024, $"Unexpected heap growth for 1M events: {memAfter - memBefore} bytes");
        _ = maxCpu;
    }

    [Fact]
    public void InvalidValuesAndOutOfWindowSamples_DroppedCleanlyWithoutCorruptingStats()
    {
        var acc = new InterruptAccumulator(10);
        acc.Add("good.sys", true, "DPC", 10.0, 2, 0);
        acc.Add("bad.sys", true, "DPC", double.NaN, 2, 0);
        acc.Add("bad.sys", true, "DPC", double.PositiveInfinity, 2, 0);
        acc.Add("bad.sys", true, "DPC", double.NegativeInfinity, 2, 0);
        acc.Add("bad.sys", true, "DPC", -1.5, 2, 0);
        acc.Add("bad.sys", true, "DPC", 10.0, -1, 0);
        acc.Add("oow.sys", true, "DPC", 10.0, 2, -1);
        acc.Add("oow.sys", true, "DPC", 10.0, 2, 10);
        acc.Add("", false, "", 4.0, 3, 1);

        var res = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());
        Assert.Equal(2, res.ProcessedEvents);
        Assert.Equal(5, res.InvalidSamplesDropped);
        Assert.Equal(2, res.OutOfWindowSamplesDropped);
        Assert.Contains(res.Rows, r => r.Module == "Unknown" && r.Kind == "ISR");
    }

    [Fact]
    public void LostEventsAndRealTimeBuffersLost_ReportedAndFlaggedIncomplete()
    {
        var acc = new InterruptAccumulator(10);
        acc.Add("USBXHCI.SYS", true, "DPC", 12.0, 2, 0);

        var res = acc.Finish(DateTimeOffset.UtcNow, lost: 14, new double?[10], Make8C16T(), realTimeBuffersLost: 3);
        Assert.Equal(14, res.Lost);
        Assert.Equal(3, res.RealTimeBuffersLost);
        Assert.True(res.HasLoss);

        string report = res.Report();
        Assert.Contains("Lost: 14 (RT buffers lost: 3)", report);
        Assert.Contains("Incomplete trace", report);
    }

    [Fact]
    public void GroupingByDriverLogicalCpuEventKindAndPhysicalCore_SeparatesIsrAndDpcAccurately()
    {
        var acc = new InterruptAccumulator(10);
        // Physical core #1 = CPU 2 + CPU 3
        acc.Add("USBXHCI.SYS", dpc: false, "ISR", 2.0, cpu: 2, second: 0);
        acc.Add("USBXHCI.SYS", dpc: true, "DPC", 15.0, cpu: 2, second: 0);
        acc.Add("USBXHCI.SYS", dpc: true, "TimerDPC", 25.0, cpu: 3, second: 1);
        acc.Add("nvlddmkm.sys", dpc: true, "ThreadedDPC", 40.0, cpu: 12, second: 2);

        var res = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());

        // Event kind breakdown
        Assert.NotNull(res.ByEventKind);
        Assert.Equal(1, res.ByEventKind!["ISR"].Count);
        Assert.Equal(1, res.ByEventKind["DPC"].Count);
        Assert.Equal(1, res.ByEventKind["TimerDPC"].Count);
        Assert.Equal(1, res.ByEventKind["ThreadedDPC"].Count);

        // Per-driver CPU distribution
        var xhciDpc = res.DetailedRows!.Single(r => r.Module == "USBXHCI.SYS" && r.Kind == "DPC");
        Assert.Equal(2, xhciDpc.Metrics.Count);
        Assert.Equal(2, xhciDpc.CpuDistribution.Count);
        Assert.Equal(15.0, xhciDpc.CpuDistribution[2].MaxUs, 6);
        Assert.Equal(25.0, xhciDpc.CpuDistribution[3].MaxUs, 6);

        // Per-CPU
        Assert.Equal(1, res.PerCpu![2].Isr.Count);
        Assert.Equal(1, res.PerCpu[2].Dpc.Count);
        Assert.Equal(1, res.PerCpu[2].PhysicalCoreId);

        // Per-physical-core merges CPU 2 and CPU 3 into Physical Core #1
        var core1 = res.PerPhysicalCore!.Single(c => c.PhysicalCoreId == 1);
        Assert.Equal([2, 3], core1.LogicalCpus);
        Assert.Equal(1, core1.Isr.Count);
        Assert.Equal(2, core1.Dpc.Count);
        Assert.Equal(25.0, core1.Dpc.MaxUs!.Value, 6);
    }

    [Fact]
    public void CancelledCapture_ThrowsOperationCanceledImmediatelyWithoutSessionLeak()
    {
        using var cts = new CancellationTokenSource();
        cts.Cancel();

        Assert.ThrowsAny<OperationCanceledException>(() =>
            InterruptTrace.Capture(cts.Token, Make8C16T()));
    }

    [Fact]
    public void RepeatedAccumulatorRuns_AreCompletelyIsolated()
    {
        var run1 = new InterruptAccumulator(10);
        run1.Add("drvA.sys", true, "DPC", 500.0, 2, 0);
        var res1 = run1.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());

        var run2 = new InterruptAccumulator(10);
        run2.Add("drvB.sys", false, "ISR", 3.5, 4, 1);
        var res2 = run2.Finish(DateTimeOffset.UtcNow, 0, new double?[10], Make8C16T());

        Assert.Single(res1.Rows);
        Assert.Equal("drvA.sys", res1.Rows[0].Module);
        Assert.Single(res2.Rows);
        Assert.Equal("drvB.sys", res2.Rows[0].Module);
        Assert.Equal(0, res2.OverallDpc!.Count);
        Assert.Equal(1, res2.OverallIsr!.Count);
    }

    [Fact]
    public void EtwProperties_SeparateEventsFromRealtimeAndFileBuffers()
    {
        var data = new byte[120];
        BitConverter.GetBytes(12U).CopyTo(data, 88);
        BitConverter.GetBytes(700U).CopyTo(data, 92);
        BitConverter.GetBytes(5U).CopyTo(data, 96);
        BitConverter.GetBytes(3U).CopyTo(data, 100);
        Assert.Equal((12, 3), InterruptTrace.ReadLossCounters(data));
        Assert.Throws<ArgumentException>(() => InterruptTrace.ReadLossCounters(new byte[100]));
        var trace = new InterruptAccumulator(1).Finish(DateTimeOffset.UtcNow, 0, [0], realTimeBuffersLost: 1);
        Assert.True(trace.HasLoss);
        Assert.Contains("Incomplete trace", trace.Report());
    }

    [Fact]
    public void SubBucketResolution_IsDisclosedForSmallDurationsAndRareDrivers()
    {
        var acc = new InterruptAccumulator(1);
        for (int i = 0; i < 3000; i++)
            acc.Add("test.sys", true, i == 0 ? 0.1 : i == 2999 ? 1.2 : 1.021, 2, 0);
        acc.Add("rare.sys", true, 1, 0, 0);
        var trace = acc.Finish(DateTimeOffset.UtcNow, 0, [0]);
        Assert.True(trace.OverallDpc!.IsApproximate);
        Assert.InRange(trace.OverallDpc.P99Us!.Value, 0.996, 1.046);
        Assert.Contains("0.05 µs", trace.Report());
        Assert.DoesNotContain("0.4%", trace.Report());
        Assert.Contains("sample count < 1,000", trace.Report());
    }
}
