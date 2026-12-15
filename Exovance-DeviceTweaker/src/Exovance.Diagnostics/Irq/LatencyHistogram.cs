using System.Numerics;

namespace Exovance.Diagnostics.Irq;

public sealed record LatencyMetricSummary(
    long Count,
    double TotalUs,
    double? MeanUs,
    double? MedianUs,
    double? P95Us,
    double? P99Us,
    double? P999Us,
    double? MaxUs,
    int? PeakCpu,
    bool IsApproximate,
    bool IsInsufficientForP999)
{
    public static LatencyMetricSummary Empty => new(0, 0, null, null, null, null, null, null, null, false, true);
}

public static class LatencyStatistics
{
    /// <summary>
    /// Exact nearest-rank percentile on an already-sorted span.
    /// </summary>
    public static double? Percentile(ReadOnlySpan<double> sortedValues, double percentile)
    {
        if (sortedValues.IsEmpty)
        {
            return null;
        }

        if (!double.IsFinite(percentile) || percentile <= 0 || percentile > 1)
        {
            throw new ArgumentOutOfRangeException(nameof(percentile));
        }

        int index = (int)Math.Ceiling(percentile * sortedValues.Length) - 1;
        return sortedValues[Math.Clamp(index, 0, sortedValues.Length - 1)];
    }
}

/// <summary>
/// Bounded-memory hybrid latency accumulator for high-volume ETW ISR/DPC streams.
/// - Up to 2048 samples: retains exact values and computes exact nearest-rank percentiles (IsApproximate = false).
/// - Above 2048 samples: transitions once into a fixed-size ~11.8 KiB log-linear HDR histogram
///   (256 linear buckets at 0.05 µs + 22 octaves × 128 sub-buckets, &lt;0.4% relative error, O(1) insert, zero per-event allocations, IsApproximate = true).
/// </summary>
public sealed class StreamingLatencyHistogram
{
    public const int ExactCapacity = 2048;
    public const int MinimumSamplesForP999 = 1000;

    private const double TicksPerMicrosecond = 20.0; // 0.05 µs base resolution
    private const int LinearBuckets = 256;
    private const int SubBucketsPerOctave = 128;
    private const int OctaveCount = 22; // up to ~26.8 seconds
    private const int OverflowBucketIndex = LinearBuckets + (OctaveCount * SubBucketsPerOctave);
    private const int TotalBuckets = OverflowBucketIndex + 1; // 3073 uints ≈ 12 KiB

    private double[]? _exact;
    private uint[]? _buckets;
    private long _count;
    private double _totalUs;
    private double _minUs = double.PositiveInfinity;
    private double _maxUs = double.NegativeInfinity;
    private int _peakCpu = -1;
    private bool _isApproximate;

    public long Count => _count;
    public double TotalUs => _totalUs;
    public double? MaxUs => _count > 0 ? _maxUs : null;
    public int? PeakCpu => _count > 0 ? _peakCpu : null;
    public bool IsApproximate => _isApproximate;

    public void Record(double us, int cpu)
    {
        if (!double.IsFinite(us) || us < 0)
        {
            return;
        }

        if (_count == 0 || us > _maxUs)
        {
            _maxUs = us;
            _peakCpu = cpu;
        }

        if (us < _minUs)
        {
            _minUs = us;
        }

        _totalUs += us;

        if (!_isApproximate)
        {
            if (_count < ExactCapacity)
            {
                if (_exact is null)
                {
                    _exact = new double[32];
                }
                else if (_count == _exact.Length)
                {
                    Array.Resize(ref _exact, Math.Min(ExactCapacity, _exact.Length * 2));
                }

                _exact[_count] = us;
                _count++;
                return;
            }

            // Transition once to fixed-size O(1) HDR histogram and release exact buffer.
            _buckets = new uint[TotalBuckets];
            for (int i = 0; i < ExactCapacity; i++)
            {
                IncrementBucket(_exact![i]);
            }
            _exact = null;
            _isApproximate = true;
        }

        IncrementBucket(us);
        _count++;
    }

    public void MergeFrom(StreamingLatencyHistogram other)
    {
        ArgumentNullException.ThrowIfNull(other);
        if (other._count == 0)
        {
            return;
        }

        if (!other._isApproximate && other._exact is not null)
        {
            for (int i = 0; i < other._count; i++)
            {
                Record(other._exact[i], other._peakCpu);
            }
            return;
        }

        EnsureHistogramMode();
        if (_count == 0 || other._maxUs > _maxUs)
        {
            _maxUs = other._maxUs;
            _peakCpu = other._peakCpu;
        }
        if (other._minUs < _minUs)
        {
            _minUs = other._minUs;
        }

        _totalUs += other._totalUs;
        _count += other._count;

        var src = other._buckets!;
        var dst = _buckets!;
        for (int i = 0; i < TotalBuckets; i++)
        {
            ulong sum = (ulong)dst[i] + src[i];
            dst[i] = sum > uint.MaxValue ? uint.MaxValue : (uint)sum;
        }
    }

    public LatencyMetricSummary Summarize()
    {
        if (_count == 0)
        {
            return LatencyMetricSummary.Empty;
        }

        double mean = _totalUs / _count;
        bool insufficientP999 = _count < MinimumSamplesForP999;

        if (!_isApproximate && _exact is not null)
        {
            var copy = new double[_count];
            Array.Copy(_exact, copy, _count);
            Array.Sort(copy);
            var span = copy.AsSpan();
            return new LatencyMetricSummary(
                _count,
                _totalUs,
                mean,
                LatencyStatistics.Percentile(span, 0.50),
                LatencyStatistics.Percentile(span, 0.95),
                LatencyStatistics.Percentile(span, 0.99),
                LatencyStatistics.Percentile(span, 0.999),
                _maxUs,
                _peakCpu,
                IsApproximate: false,
                IsInsufficientForP999: insufficientP999);
        }

        return new LatencyMetricSummary(
            _count,
            _totalUs,
            mean,
            QueryHistogramPercentile(0.50),
            QueryHistogramPercentile(0.95),
            QueryHistogramPercentile(0.99),
            QueryHistogramPercentile(0.999),
            _maxUs,
            _peakCpu,
            IsApproximate: true,
            IsInsufficientForP999: insufficientP999);
    }

    private void EnsureHistogramMode()
    {
        if (_isApproximate) return;
        _buckets = new uint[TotalBuckets];
        if (_exact is not null)
        {
            for (int i = 0; i < _count; i++)
            {
                IncrementBucket(_exact[i]);
            }
            _exact = null;
        }
        _isApproximate = true;
    }

    private void IncrementBucket(double us)
    {
        int idx = ValueToBucket(us);
        if (_buckets![idx] < uint.MaxValue)
        {
            _buckets[idx]++;
        }
    }

    private double QueryHistogramPercentile(double percentile)
    {
        long targetRank = Math.Clamp((long)Math.Ceiling(percentile * _count), 1, _count);
        long cumulative = 0;
        var buckets = _buckets!;
        for (int i = 0; i < TotalBuckets; i++)
        {
            uint c = buckets[i];
            if (c == 0) continue;
            cumulative += c;
            if (cumulative >= targetRank)
            {
                return Math.Clamp(BucketToRepresentativeUs(i), _minUs, _maxUs);
            }
        }

        return _maxUs;
    }

    private static int ValueToBucket(double us)
    {
        double scaled = us * TicksPerMicrosecond;
        if (scaled < 0.5) return 0;
        if (scaled >= ((ulong)LinearBuckets << OctaveCount))
        {
            return OverflowBucketIndex;
        }

        ulong ticks = (ulong)Math.Round(scaled);
        if (ticks < LinearBuckets)
        {
            return (int)ticks;
        }

        int msb = BitOperations.Log2(ticks); // >= 8
        int shift = msb - 7; // >= 1
        if (shift > OctaveCount)
        {
            return OverflowBucketIndex;
        }

        int sub = (int)((ticks >> shift) - SubBucketsPerOctave);
        return LinearBuckets + ((shift - 1) * SubBucketsPerOctave) + sub;
    }

    private double BucketToRepresentativeUs(int bucket)
    {
        if (bucket < LinearBuckets)
        {
            return bucket / TicksPerMicrosecond;
        }

        if (bucket >= OverflowBucketIndex)
        {
            return _maxUs;
        }

        int rem = bucket - LinearBuckets;
        int shift = (rem / SubBucketsPerOctave) + 1;
        int sub = rem % SubBucketsPerOctave;
        ulong lowTick = (ulong)(SubBucketsPerOctave + sub) << shift;
        ulong width = 1UL << shift;
        double midTick = lowTick + ((width - 1) * 0.5);
        return midTick / TicksPerMicrosecond;
    }
}
