using Exovance.Core;

namespace Exovance.Optimization;

public enum OptimizationProfile
{
    Standard,
    Compact,
    Custom
}

public sealed record DeviceAllocationDecision(
    string DeviceInstanceId,
    string FriendlyName,
    DeviceCategory Category,
    bool Skipped,
    string Reason,
    int AffinityGroup,
    IReadOnlyList<int> AssignedLogicalCpus,
    ulong? AffinityMask,
    IrqPolicy Policy,
    IrqPriority Priority,
    bool EnableMsi);

public sealed record OptimizationPlanResult(
    OptimizationProfile Profile,
    string TopologySummary,
    string? ProfileComparisonNote,
    IReadOnlyList<DeviceAllocationDecision> Decisions,
    ExecutionPlan ExecutionPlan);

public interface IOptimizationPlanner
{
    OptimizationPlanResult BuildPlan(
        string snapshotId,
        OptimizationProfile profile,
        CpuTopologySnapshot cpu,
        IReadOnlyList<PciDeviceSnapshot> devices,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId);
}

public sealed class UnifiedOptimizationPlanner : IOptimizationPlanner
{
    public OptimizationPlanResult BuildPlan(
        string snapshotId,
        OptimizationProfile profile,
        CpuTopologySnapshot cpu,
        IReadOnlyList<PciDeviceSnapshot> devices,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(snapshotId);
        ArgumentNullException.ThrowIfNull(cpu);
        ArgumentNullException.ThrowIfNull(devices);
        ArgumentNullException.ThrowIfNull(currentStatesByCanonicalId);

        if (profile == OptimizationProfile.Custom)
        {
            var emptyPlan = PlanDiffEngine.Compute(snapshotId, "Custom", currentStatesByCanonicalId, Array.Empty<PlanIntent>());
            return new OptimizationPlanResult(profile, FormatTopologySummary(cpu), "Custom profile uses user-selected manual assignments.", Array.Empty<DeviceAllocationDecision>(), emptyPlan);
        }

        // Work strictly within Group 0 for Windows IRQ affinity safety (multi-group CPUs still visible in full topology)
        var group0 = cpu.Group0Cpus;
        var primaryThreads = group0.Where(c => !c.IsSmtSibling).OrderBy(c => c.IndexInGroup).ToList();
        if (primaryThreads.Count == 0)
        {
            primaryThreads = group0.OrderBy(c => c.IndexInGroup).ToList();
        }

        // Candidate pools (always excluding CPU 0 unless single-core machine!)
        var nonZeroPrimary = primaryThreads.Where(c => c.IndexInGroup != 0).ToList();
        if (nonZeroPrimary.Count == 0)
        {
            nonZeroPrimary = primaryThreads;
        }

        var preferredGamingCcd = cpu.PreferredGamingCcd;
        bool useOffGamingCcd = (cpu.IsDualCcd || cpu.IsMultiCcd) && preferredGamingCcd is not null;

        List<LogicalCpuInfo> gpuPool;
        List<LogicalCpuInfo> highPriorityIoPool;
        List<LogicalCpuInfo> lowPriorityIoPool;

        if (useOffGamingCcd)
        {
            var offGaming = nonZeroPrimary
                .Where(c => c.CcdIndex != preferredGamingCcd!.CcdIndex)
                .OrderBy(c => c.IndexInGroup)
                .ToList();

            var fallback = offGaming.Count >= 2 ? offGaming : nonZeroPrimary;
            gpuPool = fallback.OrderByDescending(c => c.IndexInGroup).ToList();
            highPriorityIoPool = fallback.OrderBy(c => c.IndexInGroup).ToList();
            lowPriorityIoPool = fallback.OrderBy(c => c.IndexInGroup).ToList();
        }
        else if (cpu.IsHybrid)
        {
            var pCores = nonZeroPrimary
                .Where(c => c.Tier == CoreTier.Performance)
                .OrderBy(c => c.IndexInGroup)
                .ToList();
            var ringECores = nonZeroPrimary
                .Where(c => c.Tier == CoreTier.EfficiencyRing)
                .OrderBy(c => c.IndexInGroup)
                .ToList();

            // Never assign latency-sensitive interrupts to off-ring LP-E cores when P/Ring-E exist!
            gpuPool = (pCores.Count >= 2 ? pCores : nonZeroPrimary)
                .OrderByDescending(c => c.IndexInGroup)
                .ToList();
            highPriorityIoPool = (pCores.Count > 0 ? pCores : nonZeroPrimary)
                .OrderBy(c => c.IndexInGroup)
                .ToList();
            lowPriorityIoPool = (ringECores.Count > 0 ? ringECores : highPriorityIoPool)
                .OrderBy(c => c.IndexInGroup)
                .ToList();
        }
        else
        {
            // Homogeneous desktop/laptop (e.g. i7-10700KF 8C/16T: primary non-0 = 2, 4, 6, 8, 10, 12, 14)
            // High-index physical cores for GPU (12 & 14 on 8C/16T), low non-0 physical cores for USB (2), NIC (4), etc.
            gpuPool = nonZeroPrimary.OrderByDescending(c => c.IndexInGroup).ToList();
            highPriorityIoPool = nonZeroPrimary.OrderBy(c => c.IndexInGroup).ToList();
            lowPriorityIoPool = nonZeroPrimary.OrderBy(c => c.IndexInGroup).ToList();
        }

        var usedCores = new HashSet<int>();
        var decisions = new List<DeviceAllocationDecision>();
        var intents = new List<PlanIntent>();

        bool hasDiscreteGpu = devices.Any(d => d.Category == DeviceCategory.Gpu && d.GpuClass == GpuClass.Discrete);

        // 1. Allocate GPUs first (each discrete GPU gets its own 2-core pair; sole iGPU on APU also gets pinned properly)
        var gpus = devices.Where(d => d.Category == DeviceCategory.Gpu).OrderBy(d => d.InstanceId, StringComparer.Ordinal).ToList();
        foreach (var gpu in gpus)
        {
            if (gpu.GpuClass == GpuClass.Virtual)
            {
                decisions.Add(new DeviceAllocationDecision(
                    gpu.InstanceId, gpu.FriendlyName, DeviceCategory.Gpu, true,
                    "Virtual display adapter skipped.", 0, Array.Empty<int>(), null, IrqPolicy.MachineDefault, IrqPriority.Undefined, false));
                continue;
            }

            if (gpu.GpuClass == GpuClass.Integrated && hasDiscreteGpu)
            {
                // Keep MSI enabled on secondary iGPU, but do not steal P-cores or collide with dGPU!
                decisions.Add(new DeviceAllocationDecision(
                    gpu.InstanceId, gpu.FriendlyName, DeviceCategory.Gpu, false,
                    "Secondary iGPU alongside discrete GPU: keep MSI enabled with default affinity (no core collision).",
                    0, Array.Empty<int>(), null, IrqPolicy.MachineDefault, IrqPriority.Normal, true));
                AppendDeviceIntents(intents, gpu, enableMsi: true, IrqPolicy.MachineDefault, IrqPriority.Normal, null,
                    "Secondary iGPU: enable MSI without pinning cores.");
                continue;
            }

            var pair = PickDistinctCores(gpuPool, usedCores, desiredCount: 2, allowReuseIfExhausted: true);
            pair.Sort();
            ulong mask = BuildMask(pair);
            string reason = useOffGamingCcd
                ? $"Primary GPU pinned to 2 cores on off-gaming CCD ({FormatCoreList(pair)}) to protect gaming CCD."
                : $"Primary GPU pinned to 2 dedicated high-index non-0 P-cores ({FormatCoreList(pair)}).";

            decisions.Add(new DeviceAllocationDecision(
                gpu.InstanceId, gpu.FriendlyName, DeviceCategory.Gpu, false,
                reason, 0, pair, mask, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, true));
            AppendDeviceIntents(intents, gpu, true, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, mask, reason);
        }

        // 2. Allocate xHCI USB Controllers (active mouse/gaming xHCI first!)
        var xhcis = devices
            .Where(d => d.Category == DeviceCategory.UsbXhci)
            .OrderByDescending(d => d.XhciDetails?.HasHighRateGamingMouse == true)
            .ThenByDescending(d => d.XhciDetails?.IsUnused == false)
            .ThenByDescending(d => d.XhciDetails?.Origin == XhciControllerOrigin.CpuDirect)
            .ThenBy(d => d.InstanceId, StringComparer.Ordinal)
            .ToList();

        int? compactSharedPeripheralCore = null;
        int? primaryMouseXhciCore = null;

        foreach (var xhci in xhcis)
        {
            if (xhci.XhciDetails?.IsUnused == true)
            {
                decisions.Add(new DeviceAllocationDecision(
                    xhci.InstanceId, xhci.FriendlyName, DeviceCategory.UsbXhci, false,
                    "Unused xHCI controller: keep MSI enabled without reserving a dedicated CPU core.",
                    0, Array.Empty<int>(), null, IrqPolicy.MachineDefault, IrqPriority.Normal, true));
                AppendDeviceIntents(intents, xhci, true, IrqPolicy.MachineDefault, IrqPriority.Normal, null,
                    "Unused xHCI: ensure MSI is enabled with default affinity.");
                continue;
            }

            bool isPrimaryMouse = xhci.XhciDetails?.HasHighRateGamingMouse == true ||
                                  (xhci.XhciDetails?.FlattenEndpoints().Any(e => e.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle) == true);

            List<int> assigned;
            IrqPriority prio;
            string reason;

            if (isPrimaryMouse)
            {
                if (profile == OptimizationProfile.Compact && primaryMouseXhciCore.HasValue)
                {
                    assigned = [primaryMouseXhciCore.Value];
                    reason = $"Compact profile: shares dedicated mouse xHCI core CPU {primaryMouseXhciCore.Value}.";
                }
                else
                {
                    assigned = PickDistinctCores(highPriorityIoPool, usedCores, 1, allowReuseIfExhausted: true);
                    primaryMouseXhciCore = assigned[0];
                    reason = $"Primary gaming mouse xHCI isolated on dedicated non-0 core CPU {assigned[0]} (Priority=High).";
                }
                prio = IrqPriority.High;
            }
            else
            {
                if (profile == OptimizationProfile.Compact && compactSharedPeripheralCore.HasValue)
                {
                    assigned = [compactSharedPeripheralCore.Value];
                    reason = $"Compact profile: consolidated secondary xHCI on shared peripheral core CPU {compactSharedPeripheralCore.Value}.";
                }
                else
                {
                    assigned = PickDistinctCores(lowPriorityIoPool, usedCores, 1, allowReuseIfExhausted: true);
                    if (profile == OptimizationProfile.Compact)
                    {
                        compactSharedPeripheralCore = assigned[0];
                    }
                    reason = cpu.IsHybrid && lowPriorityIoPool.Any(c => c.Tier == CoreTier.EfficiencyRing)
                        ? $"Secondary xHCI offloaded to Ring-E core CPU {assigned[0]}."
                        : $"Secondary xHCI assigned to non-0 core CPU {assigned[0]}.";
                }
                prio = IrqPriority.Normal;
            }

            ulong mask = BuildMask(assigned);
            decisions.Add(new DeviceAllocationDecision(
                xhci.InstanceId, xhci.FriendlyName, DeviceCategory.UsbXhci, false,
                reason, 0, assigned, mask, IrqPolicy.SpecifiedProcessors, prio, true));
            AppendDeviceIntents(intents, xhci, true, IrqPolicy.SpecifiedProcessors, prio, mask, reason);
        }

        // 3. Allocate Physical Network Adapters (strictly skip virtual VPN/WireGuard/Hyper-V adapters!)
        var nics = devices
            .Where(d => d.Category == DeviceCategory.Network)
            .OrderBy(d => d.InstanceId, StringComparer.Ordinal)
            .ToList();

        foreach (var nic in nics)
        {
            if (nic.NetworkDetails?.IsVirtual == true)
            {
                decisions.Add(new DeviceAllocationDecision(
                    nic.InstanceId, nic.FriendlyName, DeviceCategory.Network, true,
                    $"Virtual adapter skipped ({nic.NetworkDetails.VirtualReason}).",
                    0, Array.Empty<int>(), null, IrqPolicy.MachineDefault, IrqPriority.Undefined, false));
                continue;
            }

            List<int> assigned;
            string reason;
            if (profile == OptimizationProfile.Compact && compactSharedPeripheralCore.HasValue)
            {
                assigned = [compactSharedPeripheralCore.Value];
                reason = $"Compact profile: consolidated Network NIC onto shared I/O core CPU {compactSharedPeripheralCore.Value}.";
            }
            else
            {
                assigned = PickDistinctCores(lowPriorityIoPool, usedCores, 1, allowReuseIfExhausted: true);
                if (profile == OptimizationProfile.Compact && !compactSharedPeripheralCore.HasValue)
                {
                    compactSharedPeripheralCore = assigned[0];
                }
                reason = cpu.IsHybrid && lowPriorityIoPool.Any(c => c.Tier == CoreTier.EfficiencyRing)
                    ? $"Physical NIC ({nic.NetworkDetails?.DriverModel}) offloaded to Ring-E core CPU {assigned[0]}."
                    : $"Physical NIC ({nic.NetworkDetails?.DriverModel}) isolated on dedicated non-0 core CPU {assigned[0]}.";
            }

            ulong mask = BuildMask(assigned);
            decisions.Add(new DeviceAllocationDecision(
                nic.InstanceId, nic.FriendlyName, DeviceCategory.Network, false,
                reason, 0, assigned, mask, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, true));
            AppendDeviceIntents(intents, nic, true, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, mask, reason);
        }

        // 4. Audio controllers (separate non-0 core in Standard; consolidated in Compact)
        foreach (var audio in devices.Where(d => d.Category == DeviceCategory.Audio).OrderBy(d => d.InstanceId, StringComparer.Ordinal))
        {
            List<int> assigned;
            string reason;
            if (profile == OptimizationProfile.Compact && compactSharedPeripheralCore.HasValue)
            {
                assigned = [compactSharedPeripheralCore.Value];
                reason = $"Compact profile: consolidated Audio onto shared I/O core CPU {compactSharedPeripheralCore.Value}.";
            }
            else
            {
                assigned = PickDistinctCores(lowPriorityIoPool, usedCores, 1, allowReuseIfExhausted: true);
                if (profile == OptimizationProfile.Compact && !compactSharedPeripheralCore.HasValue)
                {
                    compactSharedPeripheralCore = assigned[0];
                }
                reason = $"Audio controller assigned to non-0 core CPU {assigned[0]}.";
            }

            ulong mask = BuildMask(assigned);
            decisions.Add(new DeviceAllocationDecision(
                audio.InstanceId, audio.FriendlyName, DeviceCategory.Audio, false,
                reason, 0, assigned, mask, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, true));
            AppendDeviceIntents(intents, audio, true, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, mask, reason);
        }

        // 5. Storage (NVMe/AHCI): NEVER pin to 1 core (NVMe scales across queues), NEVER force Priority=High — only ensure MSI is enabled.
        foreach (var storage in devices.Where(d => d.Category == DeviceCategory.Storage).OrderBy(d => d.InstanceId, StringComparer.Ordinal))
        {
            string reason = "Storage controller: keep MSI enabled with MachineDefault affinity so multi-queue NVMe stays unthrottled.";
            decisions.Add(new DeviceAllocationDecision(
                storage.InstanceId, storage.FriendlyName, DeviceCategory.Storage, false,
                reason, 0, Array.Empty<int>(), null, IrqPolicy.MachineDefault, IrqPriority.Normal, true));
            AppendDeviceIntents(intents, storage, true, IrqPolicy.MachineDefault, IrqPriority.Normal, null, reason);
        }

        string? comparisonNote = null;
        if (profile == OptimizationProfile.Compact)
        {
            int nonGpuPinned = decisions.Count(d => !d.Skipped && d.Category is DeviceCategory.UsbXhci or DeviceCategory.Network or DeviceCategory.Audio && d.AssignedLogicalCpus.Count > 0);
            int distinctNonGpuCores = decisions
                .Where(d => !d.Skipped && d.Category is DeviceCategory.UsbXhci or DeviceCategory.Network or DeviceCategory.Audio)
                .SelectMany(d => d.AssignedLogicalCpus)
                .Distinct()
                .Count();

            comparisonNote = nonGpuPinned > distinctNonGpuCores
                ? $"Compact profile consolidates {nonGpuPinned} I/O devices onto {distinctNonGpuCores} core(s) to preserve maximum clean gaming cores."
                : "Compact profile produces the same core count as Standard for the currently active devices on this topology.";
        }

        var plan = PlanDiffEngine.Compute(snapshotId, profile.ToString(), currentStatesByCanonicalId, intents);
        return new OptimizationPlanResult(profile, FormatTopologySummary(cpu), comparisonNote, decisions, plan);
    }

    private static List<int> PickDistinctCores(
        List<LogicalCpuInfo> pool,
        HashSet<int> usedCores,
        int desiredCount,
        bool allowReuseIfExhausted)
    {
        var picked = new List<int>(desiredCount);
        foreach (var cpu in pool)
        {
            if (!usedCores.Contains(cpu.IndexInGroup))
            {
                picked.Add(cpu.IndexInGroup);
                usedCores.Add(cpu.IndexInGroup);
                if (picked.Count == desiredCount)
                {
                    return picked;
                }
            }
        }

        if (allowReuseIfExhausted)
        {
            foreach (var cpu in pool)
            {
                if (!picked.Contains(cpu.IndexInGroup))
                {
                    picked.Add(cpu.IndexInGroup);
                    if (picked.Count == desiredCount)
                    {
                        return picked;
                    }
                }
            }
        }

        return picked;
    }

    private static ulong BuildMask(IReadOnlyList<int> cpus)
    {
        ulong mask = 0;
        foreach (int idx in cpus)
        {
            if (idx is >= 0 and < 64)
            {
                mask |= (1UL << idx);
            }
        }
        return mask;
    }

    private static string FormatCoreList(IReadOnlyList<int> cpus) =>
        string.Join(", ", cpus.Select(c => $"CPU {c}"));

    private static string FormatTopologySummary(CpuTopologySnapshot cpu)
    {
        var parts = new List<string>
        {
            $"{cpu.BrandName} ({cpu.TotalPhysicalCores}C/{cpu.TotalLogicalCount}T)"
        };
        if (cpu.IsHybrid) parts.Add(cpu.HasLowPowerECores ? "Hybrid P+E+LP-E" : "Hybrid P+E");
        if (cpu.IsMultiCcd) parts.Add($"Multi-CCD ({cpu.CcdDomains.Count} CCDs)");
        else if (cpu.IsDualCcd) parts.Add(cpu.PreferredGamingCcd?.IsVCache == true ? "Dual-CCD 3D V-Cache" : "Dual-CCD");
        if (cpu.IsMultiGroup) parts.Add($"Multi-Group ({cpu.ProcessorGroupCount} groups, Group 0 interactive)");
        if (cpu.CppcAvailable) parts.Add(cpu.CppcComplete ? "CPPC Complete" : "CPPC Partial");
        return string.Join(" | ", parts);
    }

    private static void AppendDeviceIntents(
        List<PlanIntent> intents,
        PciDeviceSnapshot device,
        bool enableMsi,
        IrqPolicy policy,
        IrqPriority priority,
        ulong? mask,
        string reason)
    {
        var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{device.InstanceId}";
        var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
        var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";

        if (device.MsiCapability != MsiCapability.None)
        {
            intents.Add(new PlanIntent(
                new SettingTarget(device.InstanceId, msiKey, "MSISupported"),
                StateValue.Dword(enableMsi ? 1u : 0u),
                reason));
        }

        intents.Add(new PlanIntent(
            new SettingTarget(device.InstanceId, affKey, "DevicePolicy"),
            policy == IrqPolicy.MachineDefault ? StateValue.Absent() : StateValue.Dword((uint)policy),
            reason));

        intents.Add(new PlanIntent(
            new SettingTarget(device.InstanceId, affKey, "DevicePriority"),
            priority == IrqPriority.Undefined ? StateValue.Absent() : StateValue.Dword((uint)priority),
            reason));

        intents.Add(new PlanIntent(
            new SettingTarget(device.InstanceId, affKey, "AssignmentSetOverride"),
            mask.HasValue ? StateValue.FromAffinityMask(mask.Value) : StateValue.Absent(),
            reason));
    }
}

public sealed record AuditFinding(
    string DeviceInstanceId,
    string FriendlyName,
    string Category,
    string CurrentSummary,
    string RecommendedSummary,
    bool IsAligned,
    string Reason);

public sealed record AutoAuditReport(
    DateTimeOffset GeneratedAtUtc,
    OptimizationProfile ComparedProfile,
    string TopologySummary,
    int TotalDevicesEvaluated,
    int AlignedDevices,
    int DriftDevices,
    IReadOnlyList<AuditFinding> Findings);

public static class AutoAuditEngine
{
    public static AutoAuditReport Generate(
        UnifiedOptimizationPlanner planner,
        OptimizationProfile profile,
        CpuTopologySnapshot cpu,
        IReadOnlyList<PciDeviceSnapshot> devices,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId)
    {
        ArgumentNullException.ThrowIfNull(planner);
        var planResult = planner.BuildPlan(Guid.NewGuid().ToString("N"), profile, cpu, devices, currentStatesByCanonicalId);

        var entriesByDevice = planResult.ExecutionPlan.Entries
            .GroupBy(e => e.Target.DeviceInstanceId, StringComparer.OrdinalIgnoreCase)
            .ToDictionary(g => g.Key, g => g.ToList(), StringComparer.OrdinalIgnoreCase);

        var findings = new List<AuditFinding>(planResult.Decisions.Count);
        foreach (var d in planResult.Decisions)
        {
            if (d.Skipped)
            {
                findings.Add(new AuditFinding(d.DeviceInstanceId, d.FriendlyName, d.Category.ToString(), "Skipped", "Skipped", true, d.Reason));
                continue;
            }

            entriesByDevice.TryGetValue(d.DeviceInstanceId.ToUpperInvariant(), out var devEntries);
            bool aligned = devEntries is null || devEntries.All(e => !e.RequiresWrite);

            string currentSummary = devEntries is null
                ? "Unchanged"
                : string.Join(", ", devEntries.Select(e => $"{e.Target.ValueName}={e.Current.FormatDisplay()}"));

            string recSummary = d.AssignedLogicalCpus.Count > 0
                ? $"MSI={(d.EnableMsi ? "On" : "Off")}, Policy={d.Policy}, Prio={d.Priority}, CPUs=[{string.Join(",", d.AssignedLogicalCpus)}]"
                : $"MSI={(d.EnableMsi ? "On" : "Off")}, Policy={d.Policy}, Prio={d.Priority}";

            findings.Add(new AuditFinding(
                d.DeviceInstanceId,
                d.FriendlyName,
                d.Category.ToString(),
                currentSummary,
                recSummary,
                aligned,
                d.Reason));
        }

        return new AutoAuditReport(
            DateTimeOffset.UtcNow,
            profile,
            planResult.TopologySummary,
            findings.Count,
            findings.Count(f => f.IsAligned),
            findings.Count(f => !f.IsAligned),
            findings);
    }
}
