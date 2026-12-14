using Exovance.Core;

namespace Exovance.Diagnostics.RawInput;

/// <summary>
/// Deterministic, zero-UI-thread polling rate &amp; delivery interval estimator.
/// Handles batched GetRawInputBuffer deliveries accurately at 2K-8K Hz without resetting timestamps.
/// </summary>
public sealed class RawInputRateEstimator
{
    private const int MaxIntervalSamples = 1024;
    private const double WindowSeconds = 1.0;

    private readonly Queue<(double TimestampSec, int PacketCount)> _windowBatches = new();
    private readonly double[] _intervalRing = new double[MaxIntervalSamples];
    private int _ringCount;
    private int _ringHead;
    private double? _lastBatchTimestampSec;
    private int _windowPacketTotal;

    public long TotalSamples { get; private set; }
    public long BatchedPacketsCount { get; private set; }
    public long ZeroDeltaFilteredCount { get; private set; }
    public double PeakHz { get; private set; }
    public PollingRateTier StableTier { get; private set; } = PollingRateTier.Idle;
    public DateTimeOffset LastActiveUtc { get; private set; } = DateTimeOffset.MinValue;

    public void RecordZeroDeltaFiltered(int count = 1)
    {
        if (count > 0)
        {
            ZeroDeltaFilteredCount += count;
        }
    }

    public void RecordBatch(double timestampSec, int validPacketCount, DateTimeOffset utcNow)
    {
        if (validPacketCount <= 0)
        {
            return;
        }

        TotalSamples += validPacketCount;
        if (validPacketCount > 1)
        {
            BatchedPacketsCount += validPacketCount;
        }

        LastActiveUtc = utcNow;

        if (_lastBatchTimestampSec.HasValue)
        {
            double deltaSec = timestampSec - _lastBatchTimestampSec.Value;
            if (deltaSec > 0.0 && deltaSec < 0.25)
            {
                // Distribute batch duration evenly across packets in the batch (prevents 0ms spike distortion at 4K-8K Hz)
                double effectiveIntervalMs = (deltaSec * 1000.0) / validPacketCount;
                for (int i = 0; i < Math.Min(validPacketCount, 64); i++)
                {
                    _intervalRing[_ringHead] = effectiveIntervalMs;
                    _ringHead = (_ringHead + 1) % MaxIntervalSamples;
                    if (_ringCount < MaxIntervalSamples)
                    {
                        _ringCount++;
                    }
                }
            }
        }

        _lastBatchTimestampSec = timestampSec;

        _windowBatches.Enqueue((timestampSec, validPacketCount));
        _windowPacketTotal += validPacketCount;

        double cutoff = timestampSec - WindowSeconds;
        while (_windowBatches.Count > 0 && _windowBatches.Peek().TimestampSec < cutoff)
        {
            var old = _windowBatches.Dequeue();
            _windowPacketTotal -= old.PacketCount;
        }

        double currentHz = ComputeCurrentWindowHz(timestampSec);
        if (currentHz > PeakHz)
        {
            PeakHz = currentHz;
        }

        StableTier = ApplyHysteresis(StableTier, currentHz);
    }

    public (double EffectiveHz, double MedianMs, double P95Ms, double P99Ms, double JitterMs) ComputeStats(double nowTimestampSec)
    {
        double cutoff = nowTimestampSec - WindowSeconds;
        while (_windowBatches.Count > 0 && _windowBatches.Peek().TimestampSec < cutoff)
        {
            var old = _windowBatches.Dequeue();
            _windowPacketTotal -= old.PacketCount;
        }

        double hz = ComputeCurrentWindowHz(nowTimestampSec);
        if (_windowBatches.Count == 0)
        {
            StableTier = PollingRateTier.Idle;
            _ringCount = _ringHead = 0;
            _lastBatchTimestampSec = null;
        }
        if (_ringCount == 0)
        {
            return (hz, 0, 0, 0, 0);
        }

        var copy = new double[_ringCount];
        Array.Copy(_intervalRing, copy, _ringCount);
        Array.Sort(copy);

        double median = Percentile(copy, 0.50);
        double p95 = Percentile(copy, 0.95);
        double p99 = Percentile(copy, 0.99);
        double jitter = Math.Max(0.0, p95 - median);
        return (hz, median, p95, p99, jitter);
    }

    private double ComputeCurrentWindowHz(double nowTimestampSec)
    {
        if (_windowBatches.Count < 2 || _windowPacketTotal <= 1)
        {
            return 0.0;
        }

        double oldest = _windowBatches.Peek().TimestampSec;
        double span = Math.Max(nowTimestampSec - oldest, 0.05);
        if (nowTimestampSec - (_lastBatchTimestampSec ?? 0) > 1.25)
        {
            return 0.0;
        }

        // The first timestamp marks delivery of the entire oldest batch.
        return (_windowPacketTotal - _windowBatches.Peek().PacketCount) / span;
    }

    private static double Percentile(double[] sorted, double p)
    {
        if (sorted.Length == 0) return 0;
        int idx = (int)Math.Clamp(Math.Round((sorted.Length - 1) * p), 0, sorted.Length - 1);
        return sorted[idx];
    }

    public static PollingRateTier ApplyHysteresis(PollingRateTier current, double hz)
    {
        if (hz < 30.0)
        {
            return PollingRateTier.Idle;
        }

        // Hysteresis bands prevent 1980 Hz <-> 2020 Hz or 3950 Hz <-> 4050 Hz oscillation
        var candidate = hz switch
        {
            >= 6200.0 => PollingRateTier.Hz8000,
            >= 3100.0 => PollingRateTier.Hz4000,
            >= 1550.0 => PollingRateTier.Hz2000,
            >= 760.0 => PollingRateTier.Hz1000,
            >= 380.0 => PollingRateTier.Hz500,
            >= 190.0 => PollingRateTier.Hz250,
            _ => PollingRateTier.Hz125
        };

        if (current == PollingRateTier.Idle || candidate > current)
        {
            return candidate;
        }

        // Only downgrade tier if rate drops clearly below 78% of current tier nominal rate
        double downgradeThreshold = (int)current * 0.78;
        return hz < downgradeThreshold ? candidate : current;
    }
}
