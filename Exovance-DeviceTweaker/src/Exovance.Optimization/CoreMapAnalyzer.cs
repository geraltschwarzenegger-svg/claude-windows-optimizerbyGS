using Exovance.Core;

namespace Exovance.Optimization;

public enum CoreMapIssueSeverity
{
    Info,
    Warning,
    Critical
}

public enum CoreMapViewMode
{
    CurrentIrqLayout = 0,
    StandardPreview = 1,
    CompactPreview = 2,
    CompetitivePreview = 3,
    ReservedCpuSets = 4,
    DpcDistribution = 5,
    IsrDistribution = 6,
    CombinedView = 7
}

public sealed record CoreMapTelemetryMetric(
    long Count,
    double TotalUs,
    double? MeanUs,
    double? MedianUs,
    double? P95Us,
    double? P99Us,
    double? P999Us,
    double? MaxUs,
    bool IsApproximate,
    bool IsInsufficientForP999);

public sealed record CoreMapCpuTelemetry(
    int LogicalCpu,
    CoreMapTelemetryMetric Isr,
    CoreMapTelemetryMetric Dpc);

public sealed record CoreMapDeviceAssignment(
    string DeviceInstanceId,
    string FriendlyName,
    DeviceCategory Category,
    IrqPriority Priority,
    bool IsPlannedOverlay);

public sealed record CoreMapIssue(
    string Code,
    CoreMapIssueSeverity Severity,
    int LogicalCpuIndex,
    int PhysicalCoreId,
    string Title,
    string Detail);

public sealed record CoreMapCellSummary(
    LogicalCpuInfo Cpu,
    IReadOnlyList<CoreMapDeviceAssignment> Assignments,
    bool HasDirectCollision,
    bool HasSmtSiblingCollision,
    bool IsCore0Warning,
    bool IsVCacheCcdContention,
    bool IsLpELatencyWarning,
    bool CompactShared = false,
    bool IsReservedInRegistry = false,
    bool IsReservedInLiveApi = false,
    bool HasReservedIrqOverlap = false,
    CoreMapCpuTelemetry? Telemetry = null)
{
    public bool HasAnyWarning =>
        HasDirectCollision || HasSmtSiblingCollision || IsCore0Warning ||
        IsVCacheCcdContention || IsLpELatencyWarning || HasReservedIrqOverlap;
}

public sealed record CoreMapSnapshot(
    CpuTopologySnapshot Topology,
    string ModeLabel,
    IReadOnlyList<CoreMapCellSummary> Cells,
    IReadOnlyList<CoreMapIssue> Issues,
    CoreMapViewMode ViewMode = CoreMapViewMode.CurrentIrqLayout,
    ReservedCpuSetSnapshot? ReservedCpuSets = null,
    bool HasTelemetry = false)
{
    public int PinnedCoreCount => Cells.Count(c => c.Assignments.Count > 0);
    public int CompactSharedCount => Cells.Count(c => c.CompactShared);
    public int CollisionCoreCount => Cells.Count(c => c.HasDirectCollision || c.HasSmtSiblingCollision);
    public int Core0DeviceCount => Cells.FirstOrDefault(c => c.Cpu.IndexInGroup == 0)?.Assignments.Count ?? 0;
    public int ReservedCoreCount => Cells.Count(c => c.IsReservedInRegistry);
}

/// <summary>
/// Deterministic Core Map 2.0 analyzer detecting CPU 0 pinning, direct core collisions,
/// SMT physical-core sibling collisions, V-Cache CCD pollution, LP-E latency traps,
/// out-of-range masks after topology changes, ReservedCpuSets overlays, and ETW ISR/DPC distribution.
/// </summary>
public static class CoreMapAnalyzer
{
    public static CoreMapSnapshot BuildFromLiveDevices(
        CpuTopologySnapshot cpu,
        IReadOnlyList<PciDeviceSnapshot> devices,
        OptimizationPlanResult? verifiedCompact = null,
        ReservedCpuSetSnapshot? reservedCpuSets = null,
        IReadOnlyDictionary<int, CoreMapCpuTelemetry>? telemetryByCpu = null,
        CoreMapViewMode viewMode = CoreMapViewMode.CurrentIrqLayout,
        string? customModeLabel = null)
    {
        ArgumentNullException.ThrowIfNull(cpu);
        ArgumentNullException.ThrowIfNull(devices);

        var perCpu = new Dictionary<int, List<CoreMapDeviceAssignment>>();
        var outOfRangeDevices = new List<(string FriendlyName, List<int> Bits)>();
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        int group0Count = cpu.Group0Cpus.Count;

        foreach (var d in devices)
        {
            if (!seen.Add(d.InstanceId)) continue;
            if (d.AffinityGroup != 0 || d.NetworkDetails?.IsVirtual == true ||
                d.NetworkDetails?.DriverModel == NetworkDriverModel.Virtual ||
                d.GpuClass == GpuClass.Virtual ||
                !SafetyValidators.ValidatePciInstanceId(d.InstanceId).IsValid)
            {
                continue;
            }
            if (d.IrqPolicy != IrqPolicy.SpecifiedProcessors || d.AffinityMask is not ulong mask || mask == 0) continue;

            List<int>? invalidBits = null;
            for (int bit = 0; bit < 64; bit++)
            {
                if ((mask & (1UL << bit)) != 0)
                {
                    if (bit >= group0Count)
                    {
                        invalidBits ??= [];
                        invalidBits.Add(bit);
                        continue;
                    }

                    if (!perCpu.TryGetValue(bit, out var list))
                    {
                        list = new List<CoreMapDeviceAssignment>();
                        perCpu[bit] = list;
                    }
                    list.Add(new CoreMapDeviceAssignment(d.InstanceId, d.FriendlyName, d.Category, d.IrqPriority, IsPlannedOverlay: false));
                }
            }

            if (invalidBits is not null)
            {
                outOfRangeDevices.Add((d.FriendlyName, invalidBits));
            }
        }

        return Evaluate(
            cpu,
            customModeLabel ?? "Live Current State",
            perCpu,
            verifiedCompact,
            reservedCpuSets,
            telemetryByCpu,
            viewMode,
            outOfRangeDevices);
    }

    public static CoreMapSnapshot BuildFromPlannedDecisions(
        CpuTopologySnapshot cpu,
        OptimizationPlanResult planResult,
        ReservedCpuSetSnapshot? reservedCpuSets = null,
        IReadOnlyDictionary<int, CoreMapCpuTelemetry>? telemetryByCpu = null,
        CoreMapViewMode? explicitMode = null)
    {
        ArgumentNullException.ThrowIfNull(cpu);
        ArgumentNullException.ThrowIfNull(planResult);

        var perCpu = new Dictionary<int, List<CoreMapDeviceAssignment>>();
        var outOfRangeDevices = new List<(string FriendlyName, List<int> Bits)>();
        int group0Count = cpu.Group0Cpus.Count;

        foreach (var d in planResult.Decisions)
        {
            // The preview must retain pre-existing assignments on untouched devices.
            if (d.AffinityGroup != 0 || d.Policy != IrqPolicy.SpecifiedProcessors ||
                !SafetyValidators.ValidatePciInstanceId(d.DeviceInstanceId).IsValid) continue;
            var cpus = d.Skipped && d.AffinityMask is ulong preserved
                ? Enumerable.Range(0, 64).Where(bit => (preserved & (1UL << bit)) != 0)
                : d.AssignedLogicalCpus;
            List<int>? invalidBits = null;
            foreach (int idx in cpus)
            {
                if (idx < 0 || idx >= group0Count)
                {
                    invalidBits ??= [];
                    invalidBits.Add(idx);
                    continue;
                }

                if (!perCpu.TryGetValue(idx, out var list))
                {
                    list = new List<CoreMapDeviceAssignment>();
                    perCpu[idx] = list;
                }
                list.Add(new CoreMapDeviceAssignment(d.DeviceInstanceId, d.FriendlyName, d.Category, d.Priority, IsPlannedOverlay: !d.Skipped));
            }

            if (invalidBits is not null)
            {
                outOfRangeDevices.Add((d.FriendlyName, invalidBits));
            }
        }

        var mode = explicitMode ?? planResult.Profile switch
        {
            OptimizationProfile.Compact => CoreMapViewMode.CompactPreview,
            OptimizationProfile.Competitive => CoreMapViewMode.CompetitivePreview,
            _ => CoreMapViewMode.StandardPreview
        };

        return Evaluate(
            cpu,
            $"Planned Preview ({planResult.Profile})",
            perCpu,
            planResult,
            reservedCpuSets,
            telemetryByCpu,
            mode,
            outOfRangeDevices);
    }

    private static CoreMapSnapshot Evaluate(
        CpuTopologySnapshot cpu,
        string modeLabel,
        Dictionary<int, List<CoreMapDeviceAssignment>> perCpu,
        OptimizationPlanResult? plan,
        ReservedCpuSetSnapshot? reservedCpuSets,
        IReadOnlyDictionary<int, CoreMapCpuTelemetry>? telemetryByCpu,
        CoreMapViewMode viewMode,
        List<(string FriendlyName, List<int> Bits)> outOfRangeDevices)
    {
        var displayCpus = viewMode == CoreMapViewMode.ReservedCpuSets && cpu.IsMultiGroup
            ? cpu.LogicalCpus
            : cpu.Group0Cpus;

        // Only a group explicitly consolidated by Compact qualifies. Never hide
        // a GPU, a preserved mask, extra assignments or input sharing with a NIC.
        bool PlannedShare(int index, IReadOnlyList<CoreMapDeviceAssignment> actual)
        {
            if (plan?.Profile != OptimizationProfile.Compact || actual.Count < 2) return false;
            var expected = plan.Decisions.Where(d => !d.Skipped && d.AssignedLogicalCpus.Contains(index)).ToList();
            return expected.Count == actual.Count &&
                expected.All(d => d.Category is DeviceCategory.Audio or DeviceCategory.Network or DeviceCategory.UsbXhci) &&
                expected.Select(d => d.Priority).Distinct().Count() == 1 &&
                expected.All(d => actual.Any(a => a.DeviceInstanceId.Equals(d.DeviceInstanceId, StringComparison.OrdinalIgnoreCase)
                    && a.Priority == d.Priority && a.Category == d.Category));
        }

        var preferredGamingCcd = cpu.PreferredGamingCcd;
        bool hasOffGamingCcd = (cpu.IsDualCcd || cpu.IsMultiCcd) && preferredGamingCcd is not null;

        var reservedRegistrySet = reservedCpuSets?.LogicalProcessors.ToHashSet() ?? [];
        var reservedLiveSet = new HashSet<int>();
        if (reservedCpuSets is not null)
        {
            foreach (int idx in reservedCpuSets.EffectiveLiveRealTime) reservedLiveSet.Add(idx);
            foreach (int idx in reservedCpuSets.EffectiveLiveAllocated) reservedLiveSet.Add(idx);
        }

        // Track distinct devices per logical thread inside each physical core for symmetric SMT sibling collision detection.
        var byPhysicalCoreThreads = new Dictionary<(int Group, int PhysicalCoreId), List<(int GlobalIndex, HashSet<string> Devices)>>();
        foreach (var c in displayCpus)
        {
            if (c.Group != 0 || !perCpu.TryGetValue(c.IndexInGroup, out var assigned) || assigned.Count == 0) continue;
            var key = (c.Group, c.PhysicalCoreId);
            if (!byPhysicalCoreThreads.TryGetValue(key, out var threads))
            {
                threads = [];
                byPhysicalCoreThreads[key] = threads;
            }
            threads.Add((c.GlobalIndex, assigned.Select(a => a.DeviceInstanceId).ToHashSet(StringComparer.OrdinalIgnoreCase)));
        }

        var cells = new List<CoreMapCellSummary>(displayCpus.Count);
        var issues = new List<CoreMapIssue>();

        foreach (var (friendlyName, bits) in outOfRangeDevices)
        {
            issues.Add(new CoreMapIssue(
                "COREMAP_OUT_OF_RANGE_MASK",
                CoreMapIssueSeverity.Critical,
                bits[0],
                -1,
                $"Out-of-range IRQ mask on {friendlyName}",
                $"{friendlyName} references CPU bit(s) [{string.Join(", ", bits)}] outside current Group 0 topology ({cpu.Group0Cpus.Count} logical CPUs). Topology may have changed after disabling SMT or swapping CPU."));
        }

        foreach (var c in displayCpus)
        {
            var assigned = c.Group == 0 && perCpu.TryGetValue(c.IndexInGroup, out var list)
                ? (IReadOnlyList<CoreMapDeviceAssignment>)list
                : Array.Empty<CoreMapDeviceAssignment>();

            bool compactShared = c.Group == 0 && PlannedShare(c.IndexInGroup, assigned);
            bool directCollision = assigned.Count > 1 && !compactShared;

            bool smtCollision = false;
            if (assigned.Count > 0 && c.SmtPartnerGlobalIndex.HasValue &&
                byPhysicalCoreThreads.TryGetValue((c.Group, c.PhysicalCoreId), out var threads) &&
                threads.Count > 1)
            {
                var ownDevices = assigned.Select(a => a.DeviceInstanceId).ToHashSet(StringComparer.OrdinalIgnoreCase);
                foreach (var (otherGlobal, otherDevices) in threads)
                {
                    if (otherGlobal == c.GlobalIndex) continue;
                    // Symmetric check: if the sibling thread has ANY device different from a single shared device, both threads collide.
                    if (otherDevices.Any(od => !ownDevices.Contains(od)) || ownDevices.Any(d => !otherDevices.Contains(d)))
                    {
                        smtCollision = true;
                        break;
                    }
                }
            }

            bool core0Warn = c.Group == 0 && c.IndexInGroup == 0 && assigned.Count > 0;
            bool vcacheContention = hasOffGamingCcd &&
                                    preferredGamingCcd!.IsVCache &&
                                    c.CcdIndex == preferredGamingCcd.CcdIndex &&
                                    assigned.Count > 0;
            bool lpeWarn = c.Tier == CoreTier.EfficiencyLowPower && assigned.Count > 0;
            bool isReservedReg = reservedRegistrySet.Contains(c.GlobalIndex);
            bool isReservedLive = reservedLiveSet.Contains(c.GlobalIndex) || c.IsRealTime || c.IsSystemAllocated;
            bool reservedIrqOverlap = isReservedReg && assigned.Count > 0;

            CoreMapCpuTelemetry? telemetry = null;
            telemetryByCpu?.TryGetValue(c.GlobalIndex, out telemetry);

            if (core0Warn)
            {
                issues.Add(new CoreMapIssue(
                    "COREMAP_CORE0_PINNED",
                    CoreMapIssueSeverity.Warning,
                    c.IndexInGroup,
                    c.PhysicalCoreId,
                    $"CPU 0 has {assigned.Count} pinned device(s)",
                    $"{string.Join(", ", assigned.Select(a => a.FriendlyName))} pinned to CPU 0 (system timers & DPCs)."));
            }

            if (directCollision)
            {
                issues.Add(new CoreMapIssue(
                    "COREMAP_DIRECT_COLLISION",
                    CoreMapIssueSeverity.Critical,
                    c.IndexInGroup,
                    c.PhysicalCoreId,
                    $"Direct IRQ collision on CPU {c.IndexInGroup}",
                    $"{string.Join(" + ", assigned.Select(a => a.FriendlyName))} share the same logical processor."));
            }

            if (smtCollision)
            {
                issues.Add(new CoreMapIssue(
                    "COREMAP_SMT_SIBLING_COLLISION",
                    CoreMapIssueSeverity.Warning,
                    c.IndexInGroup,
                    c.PhysicalCoreId,
                    $"SMT sibling collision on physical core #{c.PhysicalCoreId} (CPU {c.IndexInGroup})",
                    "Two different devices are pinned to sibling hyper-threads of the same physical execution core."));
            }

            if (vcacheContention)
            {
                issues.Add(new CoreMapIssue(
                    "COREMAP_VCACHE_CCD_POLLUTION",
                    CoreMapIssueSeverity.Warning,
                    c.IndexInGroup,
                    c.PhysicalCoreId,
                    $"Device IRQ pinned inside 3D V-Cache gaming CCD (CPU {c.IndexInGroup})",
                    $"{string.Join(", ", assigned.Select(a => a.FriendlyName))} should move to an off-gaming CCD to keep V-Cache clean."));
            }

            if (lpeWarn)
            {
                issues.Add(new CoreMapIssue(
                    "COREMAP_LPE_LATENCY_TRAP",
                    CoreMapIssueSeverity.Warning,
                    c.IndexInGroup,
                    c.PhysicalCoreId,
                    $"Device IRQ pinned to off-ring LP-E core (CPU {c.IndexInGroup})",
                    "LP-E cores lack shared ring L3 cache and add extra interconnect latency for gaming I/O."));
            }

            if (reservedIrqOverlap)
            {
                issues.Add(new CoreMapIssue(
                    "COREMAP_IRQ_ON_RESERVED_CPUSET",
                    CoreMapIssueSeverity.Warning,
                    c.IndexInGroup,
                    c.PhysicalCoreId,
                    $"Device IRQ overlaps ReservedCpuSets on CPU {c.GlobalIndex}",
                    $"{string.Join(", ", assigned.Select(a => a.FriendlyName))} is assigned to CPU {c.GlobalIndex}, which is also marked in ReservedCpuSets."));
            }

            cells.Add(new CoreMapCellSummary(
                c,
                assigned,
                directCollision,
                smtCollision,
                core0Warn,
                vcacheContention,
                lpeWarn,
                compactShared,
                isReservedReg,
                isReservedLive,
                reservedIrqOverlap,
                telemetry));
        }

        return new CoreMapSnapshot(
            cpu,
            modeLabel,
            cells,
            issues,
            viewMode,
            reservedCpuSets,
            HasTelemetry: telemetryByCpu is { Count: > 0 });
    }
}
