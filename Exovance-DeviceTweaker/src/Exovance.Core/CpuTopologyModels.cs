namespace Exovance.Core;

public enum CpuVendor
{
    Intel,
    Amd,
    Unknown
}

public enum CoreTier
{
    Homogeneous,
    Performance,
    EfficiencyRing,
    EfficiencyLowPower
}

public sealed record LogicalCpuInfo(
    int Group,
    int IndexInGroup,
    int GlobalIndex,
    int PhysicalCoreId,
    CoreTier Tier,
    byte EfficiencyClass,
    int L3CacheDomainId,
    int CcdIndex,
    int NumaNode,
    bool IsSmtSibling,
    int? SmtPartnerGlobalIndex,
    int? CppcNominalPerformance,
    int? CppcHighestPerformance);

public sealed record CcdDomainInfo(
    int CcdIndex,
    int L3CacheDomainId,
    long L3CacheBytes,
    IReadOnlyList<int> LogicalCpuGlobalIndices,
    int PhysicalCoreCount,
    bool IsVCache,
    bool IsPreferredGamingCcd,
    double? AverageCppcHighest);

public sealed record CpuTopologySnapshot(
    CpuVendor Vendor,
    string BrandName,
    IReadOnlyList<LogicalCpuInfo> LogicalCpus,
    IReadOnlyList<CcdDomainInfo> CcdDomains,
    bool HasSmt,
    bool IsHybrid,
    bool HasLowPowerECores,
    bool IsDualCcd,
    bool IsMultiCcd,
    bool IsMultiGroup,
    int ProcessorGroupCount,
    int Group0LogicalCount,
    int TotalLogicalCount,
    int TotalPhysicalCores,
    bool CppcAvailable,
    bool CppcComplete,
    string TopologySource)
{
    public IReadOnlyList<LogicalCpuInfo> Group0Cpus => LogicalCpus.Where(c => c.Group == 0).ToList();
    public CcdDomainInfo? PreferredGamingCcd => CcdDomains.FirstOrDefault(d => d.IsPreferredGamingCcd);
}

public interface ICpuTopologyProvider
{
    CpuTopologySnapshot Inspect();
}
