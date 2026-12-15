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

[Flags]
public enum CpuSetState : byte
{
    None = 0,
    Parked = 1 << 0,
    Allocated = 1 << 1,
    AllocatedToTargetProcess = 1 << 2,
    RealTime = 1 << 3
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
    int? CppcHighestPerformance,
    uint CpuSetId = 0,
    CpuSetState CpuSetState = CpuSetState.None,
    byte SchedulingClass = 0,
    ulong AllocationTag = 0,
    long L3CacheBytes = 0)
{
    public bool IsParked => CpuSetState.HasFlag(CpuSetState.Parked);
    public bool IsAllocated => CpuSetState.HasFlag(CpuSetState.Allocated);
    public bool IsAllocatedToTargetProcess => CpuSetState.HasFlag(CpuSetState.AllocatedToTargetProcess);
    public bool IsRealTime => CpuSetState.HasFlag(CpuSetState.RealTime);
    public bool IsSystemAllocated => IsAllocated && !IsAllocatedToTargetProcess;
}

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
    string TopologySource,
    bool CpuSetTopologyVerified = false)
{
    public IReadOnlyList<LogicalCpuInfo> Group0Cpus => LogicalCpus.Where(c => c.Group == 0).ToList();
    public CcdDomainInfo? PreferredGamingCcd => CcdDomains.FirstOrDefault(d => d.IsPreferredGamingCcd);
}

public interface ICpuTopologyProvider
{
    CpuTopologySnapshot Inspect();
}
