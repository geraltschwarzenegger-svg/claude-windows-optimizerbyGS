using Exovance.Core;

namespace Exovance.Diagnostics.Cpu;

public sealed record RawLogicalCpuDescriptor(
    int Group,
    int IndexInGroup,
    int PhysicalCoreId,
    byte EfficiencyClass,
    int L3CacheDomainId,
    long L3CacheBytes,
    int NumaNode,
    uint CpuSetId = 0,
    CpuSetState CpuSetState = CpuSetState.None,
    byte SchedulingClass = 0,
    ulong AllocationTag = 0);

public static class CpuTopologyBuilder
{
    public static CpuTopologySnapshot Build(
        CpuVendor vendor,
        string brandName,
        IReadOnlyList<RawLogicalCpuDescriptor> rawCpus,
        IReadOnlyDictionary<(int Group, int Number), CppcRatingRecord>? cppcRatings,
        string topologySource)
    {
        ArgumentNullException.ThrowIfNull(rawCpus);
        if (rawCpus.Count == 0)
        {
            throw new ArgumentException("At least one logical CPU descriptor is required.", nameof(rawCpus));
        }

        var ordered = rawCpus
            .GroupBy(c => (c.Group, c.IndexInGroup))
            .Select(g => g.First())
            .OrderBy(c => c.Group)
            .ThenBy(c => c.IndexInGroup)
            .ToList();

        // Assign contiguous global indices
        var globalIndexByKey = new Dictionary<(int Group, int Index), int>(ordered.Count);
        for (int i = 0; i < ordered.Count; i++)
        {
            globalIndexByKey[(ordered[i].Group, ordered[i].IndexInGroup)] = i;
        }

        // Group by physical core ID to establish SMT relationships
        var physGroups = ordered
            .GroupBy(c => (c.Group, c.PhysicalCoreId))
            .ToDictionary(
                g => g.Key,
                g => g.OrderBy(x => x.IndexInGroup).ToList());

        bool hasSmt = physGroups.Values.Any(list => list.Count > 1);

        // Determine hybrid efficiency classes
        var distinctEffClasses = ordered.Select(c => c.EfficiencyClass).Distinct().OrderBy(x => x).ToList();
        bool hasMultipleEfficiencyClasses = distinctEffClasses.Count > 1;
        byte maxEffClass = distinctEffClasses[^1];

        // Identify P-core shared L3 domains (used to distinguish Ring-E vs LP-E on Intel Meteor/Arrow/Lunar Lake)
        var pCoreL3Domains = ordered
            .Where(c => !hasMultipleEfficiencyClasses || c.EfficiencyClass == maxEffClass)
            .Select(c => c.L3CacheDomainId)
            .Where(id => id >= 0)
            .ToHashSet();

        // AMD cache domains are a topology heuristic, not a physical CCD identifier.
        var distinctL3Domains = ordered
            .Where(c => c.L3CacheDomainId >= 0)
            .GroupBy(c => c.L3CacheDomainId)
            .OrderBy(g => g.Min(x => globalIndexByKey[(x.Group, x.IndexInGroup)]))
            .ToList();

        var ccdByL3Domain = new Dictionary<int, int>();
        if (vendor == CpuVendor.Amd)
        {
            for (int ccdIdx = 0; ccdIdx < distinctL3Domains.Count; ccdIdx++)
            {
                ccdByL3Domain[distinctL3Domains[ccdIdx].Key] = ccdIdx;
            }
        }
        else
        {
            foreach (var g in distinctL3Domains)
            {
                ccdByL3Domain[g.Key] = 0;
            }
        }

        bool knownPerformanceCache = ordered.Any(c => c.L3CacheBytes > 0 && c.EfficiencyClass == maxEffClass);
        bool hasLowPowerECores = false;
        var logicalCpus = new List<LogicalCpuInfo>(ordered.Count);

        for (int globalIdx = 0; globalIdx < ordered.Count; globalIdx++)
        {
            var raw = ordered[globalIdx];
            var siblings = physGroups[(raw.Group, raw.PhysicalCoreId)];
            bool isSmtSibling = siblings.Count > 1 && siblings[0].IndexInGroup != raw.IndexInGroup;
            int? partnerGlobal = null;
            if (siblings.Count > 1)
            {
                var partner = siblings.FirstOrDefault(s => s.IndexInGroup != raw.IndexInGroup);
                if (partner is not null)
                {
                    partnerGlobal = globalIndexByKey[(partner.Group, partner.IndexInGroup)];
                }
            }

            CoreTier tier;
            if (!hasMultipleEfficiencyClasses)
            {
                // Missing cache data alone cannot establish hybrid topology.
                tier = CoreTier.Homogeneous;
            }
            else if (raw.EfficiencyClass == maxEffClass)
            {
                tier = CoreTier.Performance;
            }
            else
            {
                // Efficiency core: check if it shares an L3 cache domain with P-cores (Ring-E) or sits off-ring (LP-E)
                bool sharesPcoreL3 = raw.L3CacheDomainId >= 0 && pCoreL3Domains.Contains(raw.L3CacheDomainId);
                if (vendor == CpuVendor.Intel && knownPerformanceCache && (!sharesPcoreL3 || raw.L3CacheBytes <= 0))
                {
                    tier = CoreTier.EfficiencyLowPower;
                    hasLowPowerECores = true;
                }
                else
                {
                    tier = CoreTier.EfficiencyRing;
                }
            }

            int ccdIndex = raw.L3CacheDomainId >= 0 && ccdByL3Domain.TryGetValue(raw.L3CacheDomainId, out int mappedCcd)
                ? mappedCcd
                : 0;

            CppcRatingRecord? rating = null;
            if (cppcRatings is not null)
            {
                cppcRatings.TryGetValue((raw.Group, raw.IndexInGroup), out rating);
            }

            logicalCpus.Add(new LogicalCpuInfo(
                raw.Group,
                raw.IndexInGroup,
                globalIdx,
                raw.PhysicalCoreId,
                tier,
                raw.EfficiencyClass,
                raw.L3CacheDomainId,
                ccdIndex,
                raw.NumaNode,
                isSmtSibling,
                partnerGlobal,
                rating?.NominalPerformance,
                rating?.HighestPerformance,
                raw.CpuSetId,
                raw.CpuSetState,
                raw.SchedulingClass,
                raw.AllocationTag,
                raw.L3CacheBytes));
        }

        // Build per-CCD domain list (never merges >2 CCDs into one bucket!)
        var ccdDomains = BuildCcdDomains(vendor, ordered, logicalCpus, ccdByL3Domain);

        int groupCount = logicalCpus.Select(c => c.Group).Distinct().Count();
        int group0Count = logicalCpus.Count(c => c.Group == 0);
        bool isMultiGroup = groupCount > 1 || logicalCpus.Count > 64;
        bool isHybrid = hasMultipleEfficiencyClasses || hasLowPowerECores;

        int ratedTotal = logicalCpus.Count(c => c.CppcHighestPerformance is > 0);
        bool cppcAvailable = ratedTotal > 0;
        bool cppcComplete = logicalCpus.Count > 0 && ratedTotal == logicalCpus.Count;

        return new CpuTopologySnapshot(
            vendor,
            string.IsNullOrWhiteSpace(brandName) ? "Unknown CPU" : brandName.Trim(),
            logicalCpus,
            ccdDomains,
            hasSmt,
            isHybrid,
            hasLowPowerECores,
            ccdDomains.Count == 2 && vendor == CpuVendor.Amd,
            ccdDomains.Count > 2 && vendor == CpuVendor.Amd,
            isMultiGroup,
            groupCount,
            group0Count,
            logicalCpus.Count,
            physGroups.Count,
            cppcAvailable,
            cppcComplete,
            topologySource);
    }

    private static List<CcdDomainInfo> BuildCcdDomains(
        CpuVendor vendor,
        List<RawLogicalCpuDescriptor> rawOrdered,
        List<LogicalCpuInfo> logicalCpus,
        Dictionary<int, int> ccdByL3Domain)
    {
        if (vendor != CpuVendor.Amd || ccdByL3Domain.Count <= 1)
        {
            long singleL3 = rawOrdered.Max(r => r.L3CacheBytes);
            var rated = logicalCpus.Where(c => c.CppcHighestPerformance is > 0).ToList();
            double? avgCppc = rated.Count > 0 ? rated.Average(c => c.CppcHighestPerformance!.Value) : null;
            int physCount = logicalCpus.Select(c => (c.Group, c.PhysicalCoreId)).Distinct().Count();
            return
            [
                new CcdDomainInfo(
                    0,
                    rawOrdered[0].L3CacheDomainId,
                    singleL3,
                    logicalCpus.Select(c => c.GlobalIndex).ToList(),
                    physCount,
                    IsVCache: vendor == CpuVendor.Amd && singleL3 >= 64L * 1024 * 1024,
                    IsPreferredGamingCcd: true,
                    avgCppc)
            ];
        }

        // Distinct AMD CCDs (2, 4, 8, ...): each keeps its OWN L3 cache size (never summed across dies!).
        var l3BytesByDomain = rawOrdered
            .Where(r => r.L3CacheDomainId >= 0)
            .GroupBy(r => r.L3CacheDomainId)
            .ToDictionary(g => g.Key, g => g.Max(x => x.L3CacheBytes));

        var rawDomains = new List<(int CcdIndex, int L3DomainId, long L3Bytes, List<int> Indices, int PhysCount, double? AvgCppc)>();

        foreach (var (l3DomainId, ccdIdx) in ccdByL3Domain.OrderBy(kv => kv.Value))
        {
            var members = logicalCpus.Where(c => c.L3CacheDomainId == l3DomainId).ToList();
            if (members.Count == 0)
            {
                continue;
            }

            long l3Bytes = l3BytesByDomain.GetValueOrDefault(l3DomainId, 0);
            int physCount = members.Select(m => (m.Group, m.PhysicalCoreId)).Distinct().Count();
            var rated = members.Where(m => m.CppcHighestPerformance is > 0).ToList();
            double? avgCppc = rated.Count > 0 ? rated.Average(m => m.CppcHighestPerformance!.Value) : null;

            rawDomains.Add((ccdIdx, l3DomainId, l3Bytes, members.Select(m => m.GlobalIndex).ToList(), physCount, avgCppc));
        }

        long maxL3 = rawDomains.Max(d => d.L3Bytes);
        long minL3 = rawDomains.Min(d => d.L3Bytes);
        bool hasAsymmetricVCache = maxL3 >= 64L * 1024 * 1024 && maxL3 > minL3;

        // Preferred gaming CCD:
        // 1. If asymmetric 3D V-Cache exists (e.g. 7950X3D/9950X3D), pick the V-Cache CCD (largest L3).
        // 2. Otherwise (e.g. 7950X/9950X), pick the CCD with highest average CPPC, falling back to CCD0.
        int preferredCcdIndex;
        if (hasAsymmetricVCache)
        {
            preferredCcdIndex = rawDomains.OrderByDescending(d => d.L3Bytes).ThenBy(d => d.CcdIndex).First().CcdIndex;
        }
        else if (rawDomains.Any(d => d.AvgCppc.HasValue))
        {
            preferredCcdIndex = rawDomains
                .OrderByDescending(d => d.AvgCppc ?? -1.0)
                .ThenBy(d => d.CcdIndex)
                .First().CcdIndex;
        }
        else
        {
            preferredCcdIndex = rawDomains[0].CcdIndex;
        }

        return rawDomains.Select(d => new CcdDomainInfo(
            d.CcdIndex,
            d.L3DomainId,
            d.L3Bytes,
            d.Indices,
            d.PhysCount,
            IsVCache: hasAsymmetricVCache ? d.L3Bytes == maxL3 : d.L3Bytes >= 64L * 1024 * 1024,
            IsPreferredGamingCcd: d.CcdIndex == preferredCcdIndex,
            d.AvgCppc)).ToList();
    }
}
