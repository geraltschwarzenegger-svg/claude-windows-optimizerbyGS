using Exovance.Core;

namespace Exovance.Optimization;

public enum CoreMapIssueSeverity
{
    Info,
    Warning,
    Critical
}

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
    bool CompactShared = false)
{
    public bool HasAnyWarning => HasDirectCollision || HasSmtSiblingCollision || IsCore0Warning || IsVCacheCcdContention || IsLpELatencyWarning;
}

public sealed record CoreMapSnapshot(
    CpuTopologySnapshot Topology,
    string ModeLabel,
    IReadOnlyList<CoreMapCellSummary> Cells,
    IReadOnlyList<CoreMapIssue> Issues)
{
    public int PinnedCoreCount => Cells.Count(c => c.Assignments.Count > 0);
    public int CompactSharedCount => Cells.Count(c => c.CompactShared);
    public int CollisionCoreCount => Cells.Count(c => c.HasDirectCollision || c.HasSmtSiblingCollision);
    public int Core0DeviceCount => Cells.FirstOrDefault(c => c.Cpu.IndexInGroup == 0)?.Assignments.Count ?? 0;
}

/// <summary>
/// Deterministic Core Map analyzer detecting CPU 0 pinning, direct core collisions,
/// SMT physical-core sibling collisions, V-Cache CCD pollution, and LP-E latency traps.
/// </summary>
public static class CoreMapAnalyzer
{
    public static CoreMapSnapshot BuildFromLiveDevices(CpuTopologySnapshot cpu, IReadOnlyList<PciDeviceSnapshot> devices, OptimizationPlanResult? verifiedCompact = null)
    {
        ArgumentNullException.ThrowIfNull(cpu);
        ArgumentNullException.ThrowIfNull(devices);

        var perCpu = new Dictionary<int, List<CoreMapDeviceAssignment>>();
        foreach (var d in devices)
        {
            if (d.AffinityGroup != 0 || d.NetworkDetails?.IsVirtual == true || d.GpuClass == GpuClass.Virtual ||
                !SafetyValidators.ValidatePciInstanceId(d.InstanceId).IsValid) continue;
            if (d.IrqPolicy != IrqPolicy.SpecifiedProcessors || d.AffinityMask is not ulong mask || mask == 0) continue;

            for (int bit = 0; bit < 64; bit++)
            {
                if ((mask & (1UL << bit)) != 0)
                {
                    if (!perCpu.TryGetValue(bit, out var list))
                    {
                        list = new List<CoreMapDeviceAssignment>();
                        perCpu[bit] = list;
                    }
                    list.Add(new CoreMapDeviceAssignment(d.InstanceId, d.FriendlyName, d.Category, d.IrqPriority, IsPlannedOverlay: false));
                }
            }
        }

        return Evaluate(cpu, "Live Current State", perCpu, verifiedCompact);
    }

    public static CoreMapSnapshot BuildFromPlannedDecisions(CpuTopologySnapshot cpu, OptimizationPlanResult planResult)
    {
        ArgumentNullException.ThrowIfNull(cpu);
        ArgumentNullException.ThrowIfNull(planResult);

        var perCpu = new Dictionary<int, List<CoreMapDeviceAssignment>>();
        foreach (var d in planResult.Decisions)
        {
            // The preview must retain pre-existing assignments on untouched devices.
            if (d.AffinityGroup != 0 || d.Policy != IrqPolicy.SpecifiedProcessors ||
                !SafetyValidators.ValidatePciInstanceId(d.DeviceInstanceId).IsValid) continue;
            var cpus = d.Skipped && d.AffinityMask is ulong preserved
                ? Enumerable.Range(0, 64).Where(bit => (preserved & (1UL << bit)) != 0)
                : d.AssignedLogicalCpus;
            foreach (int idx in cpus)
            {
                if (!perCpu.TryGetValue(idx, out var list))
                {
                    list = new List<CoreMapDeviceAssignment>();
                    perCpu[idx] = list;
                }
                list.Add(new CoreMapDeviceAssignment(d.DeviceInstanceId, d.FriendlyName, d.Category, d.Priority, IsPlannedOverlay: !d.Skipped));
            }
        }

        return Evaluate(cpu, $"Planned Preview ({planResult.Profile})", perCpu, planResult);
    }

    private static CoreMapSnapshot Evaluate(
        CpuTopologySnapshot cpu,
        string modeLabel,
        Dictionary<int, List<CoreMapDeviceAssignment>> perCpu, OptimizationPlanResult? plan)
    {
        var group0 = cpu.Group0Cpus;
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

        // Track distinct devices per PhysicalCoreId to detect SMT sibling collisions (e.g., CPU 12 + CPU 13)
        var devicesByPhysicalCore = new Dictionary<int, HashSet<string>>();
        foreach (var c in group0)
        {
            if (!perCpu.TryGetValue(c.IndexInGroup, out var assigned)) continue;
            if (!devicesByPhysicalCore.TryGetValue(c.PhysicalCoreId, out var set))
            {
                set = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
                devicesByPhysicalCore[c.PhysicalCoreId] = set;
            }
            foreach (var a in assigned)
            {
                set.Add(a.DeviceInstanceId);
            }
        }

        var cells = new List<CoreMapCellSummary>(group0.Count);
        var issues = new List<CoreMapIssue>();

        foreach (var c in group0)
        {
            var assigned = perCpu.TryGetValue(c.IndexInGroup, out var list)
                ? (IReadOnlyList<CoreMapDeviceAssignment>)list
                : Array.Empty<CoreMapDeviceAssignment>();

            bool compactShared = PlannedShare(c.IndexInGroup, assigned);
            bool directCollision = assigned.Count > 1 && !compactShared;
            bool smtCollision = false;
            if (assigned.Count > 0 && c.SmtPartnerGlobalIndex.HasValue &&
                devicesByPhysicalCore.TryGetValue(c.PhysicalCoreId, out var physDevices) &&
                physDevices.Count > assigned.Count)
            {
                smtCollision = true;
            }

            bool core0Warn = c.IndexInGroup == 0 && assigned.Count > 0;
            bool vcacheContention = hasOffGamingCcd &&
                                    preferredGamingCcd!.IsVCache &&
                                    c.CcdIndex == preferredGamingCcd.CcdIndex &&
                                    assigned.Count > 0;
            bool lpeWarn = c.Tier == CoreTier.EfficiencyLowPower && assigned.Count > 0;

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

            cells.Add(new CoreMapCellSummary(c, assigned, directCollision, smtCollision, core0Warn, vcacheContention, lpeWarn, compactShared));
        }

        return new CoreMapSnapshot(cpu, modeLabel, cells, issues);
    }
}
