using Exovance.Core;

namespace Exovance.Optimization;

public enum OptimizationProfile
{
    Standard,
    Compact,
    Custom,
    Competitive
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

    OptimizationPlanResult BuildPlan(
        string snapshotId,
        OptimizationProfile profile,
        CpuTopologySnapshot cpu,
        IReadOnlyList<PciDeviceSnapshot> devices,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId,
        ReservedCpuSetSnapshot? reservedCpuSets);
}

public sealed class UnifiedOptimizationPlanner : IOptimizationPlanner
{
    public OptimizationPlanResult BuildPlan(
        string snapshotId,
        OptimizationProfile profile,
        CpuTopologySnapshot cpu,
        IReadOnlyList<PciDeviceSnapshot> devices,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId) =>
        BuildPlan(snapshotId, profile, cpu, devices, currentStatesByCanonicalId, reservedCpuSets: null);

    public OptimizationPlanResult BuildPlan(
        string snapshotId,
        OptimizationProfile profile,
        CpuTopologySnapshot cpu,
        IReadOnlyList<PciDeviceSnapshot> devices,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId,
        ReservedCpuSetSnapshot? reservedCpuSets)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(snapshotId);
        ArgumentNullException.ThrowIfNull(cpu);
        ArgumentNullException.ThrowIfNull(devices);
        ArgumentNullException.ThrowIfNull(currentStatesByCanonicalId);

        if (profile == OptimizationProfile.Custom || !Enum.IsDefined(profile))
        {
            var emptyPlan = PlanDiffEngine.Compute(snapshotId, "Custom", currentStatesByCanonicalId, Array.Empty<PlanIntent>());
            return new OptimizationPlanResult(profile, FormatTopologySummary(cpu), "Custom profile uses user-selected manual assignments.", Array.Empty<DeviceAllocationDecision>(), emptyPlan);
        }

        // This backend cannot bind a registry mask to a specific processor group.
        bool multiGroup = cpu.IsMultiGroup || cpu.ProcessorGroupCount > 1 || cpu.LogicalCpus.Any(c => c.Group != 0);
        var group0 = cpu.Group0Cpus;
        var nonZeroPrimary = group0
            .Where(c => !c.IsSmtSibling && c.IndexInGroup != 0 && c.Tier != CoreTier.EfficiencyLowPower)
            .OrderBy(c => c.IndexInGroup)
            .DistinctBy(c => c.PhysicalCoreId)
            .ToList();

        // Do not guess processor numbers when the native topology query failed. A
        // fallback count does not describe physical cores, SMT or processor groups.
        if (multiGroup || group0.Count != cpu.Group0LogicalCount || group0.Count is 0 or > 64 ||
            group0.Any(c => c.IndexInGroup < 0 || c.IndexInGroup >= group0.Count) ||
            group0.Select(c => c.IndexInGroup).Distinct().Count() != group0.Count ||
            nonZeroPrimary.Count == 0 || cpu.TopologySource == "Environment.ProcessorCount fallback")
        {
            string note = multiGroup
                ? "Multiple processor groups detected. Automatic IRQ affinity is disabled because a mask alone cannot select a group."
                : "No reliable non-zero primary processor available in group 0. No automatic changes.";
            var emptyPlan = PlanDiffEngine.Compute(snapshotId, profile.ToString(), currentStatesByCanonicalId, []);
            return new OptimizationPlanResult(profile, FormatTopologySummary(cpu), note,
                devices.Select(d => SkipDevice(d, note)).ToArray(), emptyPlan);
        }

        var preferredGamingCcd = cpu.PreferredGamingCcd;
        bool useOffGamingCcd = (cpu.IsDualCcd || cpu.IsMultiCcd) && preferredGamingCcd is not null;

        // Pre-existing ReservedCpuSets are NEVER modified by Standard/Compact/Competitive.
        // Prefer unreserved physical cores first when avoiding contention with already-reserved sets.
        var reservedCpuSetPhysCores = new HashSet<int>();
        if (reservedCpuSets is { IsCorrupted: false, LogicalProcessors.Count: > 0 })
        {
            foreach (int globalIdx in reservedCpuSets.LogicalProcessors)
            {
                var lp = group0.FirstOrDefault(c => c.GlobalIndex == globalIdx);
                if (lp is not null)
                {
                    reservedCpuSetPhysCores.Add(lp.PhysicalCoreId);
                }
            }
        }

        List<LogicalCpuInfo> OrderAvoidingReserved(IEnumerable<LogicalCpuInfo> source) =>
            reservedCpuSetPhysCores.Count == 0
                ? source.ToList()
                : source.OrderBy(c => reservedCpuSetPhysCores.Contains(c.PhysicalCoreId) ? 1 : 0).ToList();

        List<LogicalCpuInfo> gpuPool;
        List<LogicalCpuInfo> highPriorityIoPool;
        List<LogicalCpuInfo> lowPriorityIoPool;
        bool restrictToOffGamingCcd = false;

        if (useOffGamingCcd)
        {
            var offGaming = nonZeroPrimary
                .Where(c => c.CcdIndex != preferredGamingCcd!.CcdIndex)
                .OrderBy(c => c.IndexInGroup)
                .ToList();

            bool vcachePreferred = preferredGamingCcd!.IsVCache;
            var targetCcd = (offGaming.Count >= 2 || (vcachePreferred && offGaming.Count >= 1))
                ? offGaming
                : nonZeroPrimary;
            restrictToOffGamingCcd = vcachePreferred && offGaming.Count >= 1;

            gpuPool = OrderAvoidingReserved(targetCcd.OrderByDescending(c => c.IndexInGroup));
            highPriorityIoPool = OrderAvoidingReserved(targetCcd.OrderBy(c => c.IndexInGroup));
            lowPriorityIoPool = OrderAvoidingReserved(targetCcd.OrderBy(c => c.IndexInGroup));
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

            // Never assign latency-sensitive interrupts to off-ring LP-E cores when P/Ring-E exist.
            // On tiny P-core hybrid CPUs (e.g. 2P+8E with only 1 non-0 P-core), avoid splitting GPU across P+E
            // and keep that sole P-core available for primary gaming input.
            gpuPool = OrderAvoidingReserved((pCores.Count >= 2 ? pCores : (pCores.Count == 1 && ringECores.Count == 0 ? pCores : (ringECores.Count > 0 ? ringECores : nonZeroPrimary)))
                .OrderByDescending(c => c.IndexInGroup));
            highPriorityIoPool = OrderAvoidingReserved((pCores.Count > 0 ? pCores : nonZeroPrimary)
                .OrderBy(c => c.IndexInGroup));
            lowPriorityIoPool = OrderAvoidingReserved((ringECores.Count > 0 ? ringECores : highPriorityIoPool)
                .OrderBy(c => c.IndexInGroup));
        }
        else
        {
            // Homogeneous desktop/laptop (e.g. i7-10700KF 8C/16T: primary non-0 = 2, 4, 6, 8, 10, 12, 14)
            // High-index physical cores for GPU (12 & 14 on 8C/16T), low non-0 physical cores for USB (2), NIC (4), etc.
            gpuPool = OrderAvoidingReserved(nonZeroPrimary.OrderByDescending(c => c.IndexInGroup));
            highPriorityIoPool = OrderAvoidingReserved(nonZeroPrimary.OrderBy(c => c.IndexInGroup));
            lowPriorityIoPool = OrderAvoidingReserved(nonZeroPrimary.OrderBy(c => c.IndexInGroup));
        }

        var usedCores = new HashSet<int>();
        var protectedCores = new HashSet<int>(); // GPU and primary gaming mouse xHCI cores (avoid reusing for overflow I/O)
        var coreLoad = new Dictionary<int, int>();
        var decisions = new List<DeviceAllocationDecision>();
        var intents = new List<PlanIntent>();

        // A missing virtual marker does not make a USB NIC or a software adapter a PCI target.
        var candidates = new List<PciDeviceSnapshot>();
        var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        foreach (var device in devices)
        {
            if (!seen.Add(device.InstanceId)) continue;
            if (device.NetworkDetails?.IsVirtual == true || device.NetworkDetails?.DriverModel == NetworkDriverModel.Virtual ||
                device.GpuClass == GpuClass.Virtual || !SafetyValidators.ValidatePciInstanceId(device.InstanceId).IsValid)
            {
                decisions.Add(SkipDevice(device, "Virtual or non-PCI device. No interrupt overrides."));
            }
            else if (device.AffinityGroup != 0)
            {
                decisions.Add(SkipDevice(device, "Only group 0 can be targeted by this planner."));
            }
            else if (device.Category is DeviceCategory.Storage or DeviceCategory.Other)
            {
                decisions.Add(SkipDevice(device, "Preserve driver settings and existing interrupt policy."));
            }
            else
            {
                candidates.Add(device);
            }
        }
        devices = candidates;
        bool hasDiscreteGpu = devices.Any(d => d.Category == DeviceCategory.Gpu && d.GpuClass == GpuClass.Discrete);

        static bool Input(PciDeviceSnapshot d) => d.XhciDetails is { } usb &&
            (usb.HasHighRateGamingMouse || usb.FlattenEndpoints().Any(e => e.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle));
        static int UsbLoad(PciDeviceSnapshot d) => d.XhciDetails?.FlattenEndpoints().Count(e =>
            e.Role is UsbDeviceRole.Audio or UsbDeviceRole.AudioDuplex or UsbDeviceRole.Microphone
                or UsbDeviceRole.Camera or UsbDeviceRole.Storage) ?? 0;

        // Reserve even the primary thread of a core with a preserved SMT assignment.
        ulong pinned = decisions.Where(d => d.AffinityGroup == 0 && d.Policy == IrqPolicy.SpecifiedProcessors)
            .Aggregate(0UL, (m, d) => m | (d.AffinityMask ?? 0));
        foreach (var d in devices.Where(d => d.IrqPolicy == IrqPolicy.SpecifiedProcessors &&
            (d.XhciDetails?.IsUnused == true || (d.GpuClass == GpuClass.Integrated && hasDiscreteGpu))))
            pinned |= d.AffinityMask ?? 0;
        var reserved = group0.Where(c => (pinned & (1UL << c.IndexInGroup)) != 0)
            .Select(c => c.PhysicalCoreId).ToHashSet();
        foreach (var c in nonZeroPrimary.Where(c => reserved.Contains(c.PhysicalCoreId)))
            usedCores.Add(c.IndexInGroup);

        // Fall back to an unused eligible core before reusing a busy one,
        // EXCEPT on Dual-CCD 3D V-Cache where overflow I/O stays off the V-Cache gaming CCD.
        if (!restrictToOffGamingCcd)
        {
            highPriorityIoPool = highPriorityIoPool.Union(OrderAvoidingReserved(nonZeroPrimary)).ToList();
            lowPriorityIoPool = lowPriorityIoPool.Union(OrderAvoidingReserved(nonZeroPrimary)).ToList();
            if (!cpu.IsHybrid)
            {
                gpuPool = gpuPool.Union(OrderAvoidingReserved(nonZeroPrimary.OrderByDescending(c => c.IndexInGroup))).ToList();
            }
        }
        int mouseCount = devices.Count(d => d.Category == DeviceCategory.UsbXhci && d.XhciDetails?.IsUnused != true && Input(d));
        int otherIoDemand = devices.Count(d =>
            (d.Category == DeviceCategory.UsbXhci && d.XhciDetails?.IsUnused != true && !Input(d)) ||
            d.Category is DeviceCategory.Network or DeviceCategory.Audio);
        bool competitive = profile == OptimizationProfile.Competitive;

        // 1. Leave dedicated primaries for input & remaining devices on small machines.
        // Competitive also avoids spending a second CPU on a GPU with only one observed interrupt.
        var gpus = devices.Where(d => d.Category == DeviceCategory.Gpu).OrderBy(d => d.InstanceId, StringComparer.Ordinal).ToList();
        var eligibleGpus = gpus.Where(g => !(g.GpuClass == GpuClass.Integrated && hasDiscreteGpu)).ToList();
        int remainingEligibleGpus = eligibleGpus.Count;

        foreach (var gpu in gpus)
        {
            if (gpu.GpuClass == GpuClass.Integrated && hasDiscreteGpu)
            {
                decisions.Add(SkipDevice(gpu, "Keep the secondary iGPU's existing settings."));
                continue;
            }

            int free = gpuPool.Count(c => !usedCores.Contains(c.IndexInGroup));
            int reserveForOtherIo = profile == OptimizationProfile.Compact
                ? (otherIoDemand > 0 ? 1 : 0)
                : otherIoDemand;
            int minimumReserveForOthers = (remainingEligibleGpus - 1) + mouseCount + reserveForOtherIo;
            int wanted = (competitive && gpu.LiveIrqVectors.Count == 1) || free < minimumReserveForOthers + 2 ? 1 : 2;
            remainingEligibleGpus--;

            var pair = PickDistinctCores(gpuPool, usedCores, coreLoad, protectedCores, wanted, allowReuseIfExhausted: true, preferAvoidProtected: true);
            pair.Sort();
            foreach (int cIdx in pair) protectedCores.Add(cIdx);
            ulong mask = BuildMask(pair);
            string reason = $"GPU on {FormatCoreList(pair)}. " + (competitive && gpu.LiveIrqVectors.Count == 1
                ? "Competitive: one IRQ observed, reserve capacity for input."
                : wanted == 1 ? "Limited free cores, leave room for input." : "Separate physical cores where available.");

            decisions.Add(new DeviceAllocationDecision(
                gpu.InstanceId, gpu.FriendlyName, DeviceCategory.Gpu, false,
                reason, 0, pair, mask, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, gpu.MsiEnabled));
            AppendDeviceIntents(intents, currentStatesByCanonicalId, gpu, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, mask, reason);
        }

        // 2. Allocate xHCI USB Controllers (active mouse/gaming xHCI first; clean CPU-Direct preferred before noisy load!)
        var xhcis = devices
            .Where(d => d.Category == DeviceCategory.UsbXhci)
            .OrderByDescending(Input)
            .ThenByDescending(d => d.XhciDetails?.HasHighRateGamingMouse == true)
            .ThenByDescending(d => d.XhciDetails?.Origin == XhciControllerOrigin.CpuDirect)
            .ThenByDescending(d => d.XhciDetails?.IsUnused == false)
            .ThenByDescending(UsbLoad)
            .ThenBy(d => d.InstanceId, StringComparer.Ordinal)
            .ToList();

        int? compactSharedPeripheralCore = null;
        int? primaryMouseXhciCore = null;

        foreach (var xhci in xhcis)
        {
            if (xhci.XhciDetails?.IsUnused == true)
            {
                decisions.Add(SkipDevice(xhci, "No active USB endpoints detected. Keep controller settings."));
                continue;
            }

            bool isPrimaryMouse = Input(xhci);

            List<int> assigned;
            IrqPriority prio;
            string reason;

            if (isPrimaryMouse)
            {
                if (profile == OptimizationProfile.Compact && primaryMouseXhciCore.HasValue)
                {
                    assigned = [primaryMouseXhciCore.Value];
                    coreLoad[primaryMouseXhciCore.Value] = coreLoad.GetValueOrDefault(primaryMouseXhciCore.Value) + 1;
                    reason = $"Compact profile: shares mouse xHCI core CPU {primaryMouseXhciCore.Value}.";
                }
                else
                {
                    assigned = PickDistinctCores(highPriorityIoPool, usedCores, coreLoad, protectedCores, 1, allowReuseIfExhausted: true, preferAvoidProtected: true);
                    primaryMouseXhciCore = assigned[0];
                    protectedCores.Add(assigned[0]);
                    reason = $"Primary gaming mouse xHCI assigned to non-0 core CPU {assigned[0]} (Priority=High).";
                }
                if (UsbLoad(xhci) > 0) reason += $" Shared USB controller: {UsbLoad(xhci)} audio/camera/storage endpoint(s).";
                prio = IrqPriority.High;
            }
            else
            {
                if (profile == OptimizationProfile.Compact && compactSharedPeripheralCore.HasValue)
                {
                    assigned = [compactSharedPeripheralCore.Value];
                    coreLoad[compactSharedPeripheralCore.Value] = coreLoad.GetValueOrDefault(compactSharedPeripheralCore.Value) + 1;
                    reason = $"Compact profile: consolidated secondary xHCI on shared peripheral core CPU {compactSharedPeripheralCore.Value}.";
                }
                else
                {
                    assigned = PickDistinctCores(lowPriorityIoPool, usedCores, coreLoad, protectedCores, 1, allowReuseIfExhausted: true, preferAvoidProtected: true);
                    if (profile == OptimizationProfile.Compact)
                    {
                        compactSharedPeripheralCore = assigned[0];
                    }
                    reason = cpu.IsHybrid && lowPriorityIoPool.Any(c => c.IndexInGroup == assigned[0] && c.Tier == CoreTier.EfficiencyRing)
                        ? $"Secondary xHCI offloaded to Ring-E core CPU {assigned[0]}."
                        : $"Secondary xHCI assigned to non-0 core CPU {assigned[0]}.";
                }
                prio = IrqPriority.Normal;
            }

            ulong mask = BuildMask(assigned);
            decisions.Add(new DeviceAllocationDecision(
                xhci.InstanceId, xhci.FriendlyName, DeviceCategory.UsbXhci, false,
                reason, 0, assigned, mask, IrqPolicy.SpecifiedProcessors, prio, xhci.MsiEnabled));
            AppendDeviceIntents(intents, currentStatesByCanonicalId, xhci, IrqPolicy.SpecifiedProcessors, prio, mask, reason);
        }

        // 3. Allocate Physical Network Adapters (strictly skip virtual VPN/WireGuard/Hyper-V adapters!)
        var nics = devices
            .Where(d => d.Category == DeviceCategory.Network)
            .OrderBy(d => d.InstanceId, StringComparer.Ordinal)
            .ToList();

        foreach (var nic in nics)
        {
            List<int> assigned;
            string reason;
            if (profile == OptimizationProfile.Compact && compactSharedPeripheralCore.HasValue)
            {
                assigned = [compactSharedPeripheralCore.Value];
                coreLoad[compactSharedPeripheralCore.Value] = coreLoad.GetValueOrDefault(compactSharedPeripheralCore.Value) + 1;
                reason = $"Compact profile: consolidated Network NIC onto shared I/O core CPU {compactSharedPeripheralCore.Value}.";
            }
            else
            {
                assigned = PickDistinctCores(lowPriorityIoPool, usedCores, coreLoad, protectedCores, 1, allowReuseIfExhausted: true, preferAvoidProtected: true);
                if (profile == OptimizationProfile.Compact && !compactSharedPeripheralCore.HasValue)
                {
                    compactSharedPeripheralCore = assigned[0];
                }
                reason = cpu.IsHybrid && lowPriorityIoPool.Any(c => c.IndexInGroup == assigned[0] && c.Tier == CoreTier.EfficiencyRing)
                    ? $"Physical NIC ({nic.NetworkDetails?.DriverModel}) offloaded to Ring-E core CPU {assigned[0]}."
                    : $"Physical NIC ({nic.NetworkDetails?.DriverModel}) assigned to non-0 core CPU {assigned[0]}.";
            }

            var rss = nic.NetworkDetails?.LiveCimRss;
            if (rss is { Enabled: true, CimSource: 2, BaseProcessorGroup: 0, MaxProcessorGroup: 0 } && rss.BaseProcessor is int first && rss.MaxProcessor is int last && first <= last)
            {
                bool inside = assigned[0] >= first && assigned[0] <= last;
                reason += $" Live RSS CPU {first}–{last}: IRQ {(inside ? "inside" : "outside")} range. Independent settings, RSS unchanged.";
            }
            if (nic.NetworkDetails?.HasRssDrift == true) reason += " Check RSS drift in Network.";
            ulong mask = BuildMask(assigned);
            decisions.Add(new DeviceAllocationDecision(
                nic.InstanceId, nic.FriendlyName, DeviceCategory.Network, false,
                reason, 0, assigned, mask, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, nic.MsiEnabled));
            AppendDeviceIntents(intents, currentStatesByCanonicalId, nic, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, mask, reason);
        }

        // 4. Audio controllers (separate non-0 core in Standard; consolidated in Compact)
        foreach (var audio in devices.Where(d => d.Category == DeviceCategory.Audio).OrderBy(d => d.InstanceId, StringComparer.Ordinal))
        {
            List<int> assigned;
            string reason;
            if (profile == OptimizationProfile.Compact && compactSharedPeripheralCore.HasValue)
            {
                assigned = [compactSharedPeripheralCore.Value];
                coreLoad[compactSharedPeripheralCore.Value] = coreLoad.GetValueOrDefault(compactSharedPeripheralCore.Value) + 1;
                reason = $"Compact profile: consolidated Audio onto shared I/O core CPU {compactSharedPeripheralCore.Value}.";
            }
            else
            {
                assigned = PickDistinctCores(lowPriorityIoPool, usedCores, coreLoad, protectedCores, 1, allowReuseIfExhausted: true, preferAvoidProtected: true);
                if (profile == OptimizationProfile.Compact && !compactSharedPeripheralCore.HasValue)
                {
                    compactSharedPeripheralCore = assigned[0];
                }
                reason = cpu.IsHybrid && lowPriorityIoPool.Any(c => c.IndexInGroup == assigned[0] && c.Tier == CoreTier.EfficiencyRing)
                    ? $"Audio controller offloaded to Ring-E core CPU {assigned[0]}."
                    : $"Audio controller assigned to non-0 core CPU {assigned[0]}.";
            }

            ulong mask = BuildMask(assigned);
            decisions.Add(new DeviceAllocationDecision(
                audio.InstanceId, audio.FriendlyName, DeviceCategory.Audio, false,
                reason, 0, assigned, mask, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, audio.MsiEnabled));
            AppendDeviceIntents(intents, currentStatesByCanonicalId, audio, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, mask, reason);
        }

        string? comparisonNote = competitive
            ? "Experimental. Compare frame times before keeping this profile. MSI, RSS and GPU priority boost are not enabled by this profile."
            : null;
        if (profile == OptimizationProfile.Compact)
        {
            int nonGpuPinned = decisions.Count(d => !d.Skipped && d.Category is DeviceCategory.UsbXhci or DeviceCategory.Network or DeviceCategory.Audio && d.AssignedLogicalCpus.Count > 0);
            int distinctNonGpuCores = decisions
                .Where(d => !d.Skipped && d.Category is DeviceCategory.UsbXhci or DeviceCategory.Network or DeviceCategory.Audio)
                .SelectMany(d => d.AssignedLogicalCpus)
                .Distinct()
                .Count();

            comparisonNote = nonGpuPinned > distinctNonGpuCores
                ? $"Compact profile assigns {nonGpuPinned} I/O devices to {distinctNonGpuCores} core(s)."
                : "No I/O core sharing in this Compact plan.";
        }

        if (reservedCpuSets is { ValueExists: true, LogicalProcessors.Count: > 0 })
        {
            string rcsNote = $"Existing ReservedCpuSets ({reservedCpuSets.LogicalProcessors.Count} CPU(s)) preserved unchanged.";
            comparisonNote = string.IsNullOrWhiteSpace(comparisonNote) ? rcsNote : $"{rcsNote} {comparisonNote}";
        }

        var shared = decisions.Where(d => !d.Skipped).SelectMany(d => d.AssignedLogicalCpus)
            .GroupBy(i => i).Where(g => g.Count() > 1 || reserved.Contains(group0.First(c => c.IndexInGroup == g.Key).PhysicalCoreId))
            .Select(g => g.Key).ToArray();
        if (shared.Length > 0)
            comparisonNote = $"Shared assignments: {FormatCoreList(shared)}. " + comparisonNote;
        var plan = PlanDiffEngine.Compute(snapshotId, profile.ToString(), currentStatesByCanonicalId, intents);
        return new OptimizationPlanResult(profile, FormatTopologySummary(cpu), comparisonNote, decisions, plan);
    }

    private static DeviceAllocationDecision SkipDevice(PciDeviceSnapshot d, string reason) =>
        new(d.InstanceId, d.FriendlyName, d.Category, true, reason, d.AffinityGroup,
            Array.Empty<int>(), d.GpuClass == GpuClass.Virtual || d.NetworkDetails?.IsVirtual == true ||
                d.NetworkDetails?.DriverModel == NetworkDriverModel.Virtual ? null : d.AffinityMask,
            d.IrqPolicy, d.IrqPriority, d.MsiEnabled);

    private static List<int> PickDistinctCores(
        List<LogicalCpuInfo> pool,
        HashSet<int> usedCores,
        Dictionary<int, int> coreLoad,
        HashSet<int> protectedCores,
        int desiredCount,
        bool allowReuseIfExhausted,
        bool preferAvoidProtected)
    {
        var picked = new List<int>(desiredCount);
        foreach (var cpu in pool)
        {
            if (!usedCores.Contains(cpu.IndexInGroup))
            {
                picked.Add(cpu.IndexInGroup);
                usedCores.Add(cpu.IndexInGroup);
                coreLoad[cpu.IndexInGroup] = coreLoad.GetValueOrDefault(cpu.IndexInGroup) + 1;
                if (picked.Count == desiredCount)
                {
                    return picked;
                }
            }
        }

        if (allowReuseIfExhausted)
        {
            // When cores are exhausted, pick the least-loaded non-protected (non-GPU, non-mouse) core first.
            var candidates = pool
                .Where(c => !picked.Contains(c.IndexInGroup))
                .OrderBy(c => preferAvoidProtected && protectedCores.Contains(c.IndexInGroup) ? 1 : 0)
                .ThenBy(c => coreLoad.GetValueOrDefault(c.IndexInGroup))
                .ToList();

            foreach (var cpu in candidates)
            {
                picked.Add(cpu.IndexInGroup);
                coreLoad[cpu.IndexInGroup] = coreLoad.GetValueOrDefault(cpu.IndexInGroup) + 1;
                if (picked.Count == desiredCount)
                {
                    return picked;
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
        if (cpu.IsMultiGroup) parts.Add($"Multi-Group ({cpu.ProcessorGroupCount} groups, read-only)");
        if (cpu.CppcAvailable) parts.Add(cpu.CppcComplete ? "CPPC Complete" : "CPPC Partial");
        return string.Join(" | ", parts);
    }

    private static void AppendDeviceIntents(
        List<PlanIntent> intents,
        IReadOnlyDictionary<string, StateValue> currentStates,
        PciDeviceSnapshot device,
        IrqPolicy policy,
        IrqPriority priority,
        ulong? mask,
        string reason)
    {
        var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{device.InstanceId}";
        // PCI capability alone does not establish that the driver opted in
        // to MSI. Keep MSISupported and MessageNumberLimit for explicit edits.
        var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";

        intents.Add(new PlanIntent(
            new SettingTarget(device.InstanceId, affKey, "DevicePolicy"),
            policy == IrqPolicy.MachineDefault ? StateValue.Absent() : StateValue.Dword((uint)policy),
            reason));

        intents.Add(new PlanIntent(
            new SettingTarget(device.InstanceId, affKey, "DevicePriority"),
            priority == IrqPriority.Undefined ? StateValue.Absent() : StateValue.Dword((uint)priority),
            reason));

        var target = new SettingTarget(device.InstanceId, affKey, "AssignmentSetOverride");
        currentStates.TryGetValue(target.CanonicalId, out var existing);
        intents.Add(new PlanIntent(
            target,
            mask.HasValue ? StateValue.FromAffinityMask(mask.Value, existing) : StateValue.Absent(),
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
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId,
        ReservedCpuSetSnapshot? reservedCpuSets = null)
    {
        ArgumentNullException.ThrowIfNull(planner);
        var planResult = planner.BuildPlan(Guid.NewGuid().ToString("N"), profile, cpu, devices, currentStatesByCanonicalId, reservedCpuSets);

        var entriesByDevice = planResult.ExecutionPlan.Entries
            .GroupBy(e => e.Target.DeviceInstanceId, StringComparer.OrdinalIgnoreCase)
            .ToDictionary(g => g.Key, g => g.ToList(), StringComparer.OrdinalIgnoreCase);

        var findings = new List<AuditFinding>(planResult.Decisions.Count);
        foreach (var d in planResult.Decisions)
        {
            if (d.Skipped)
            {
                // Excluded devices were never checked for alignment.
                continue;
            }

            entriesByDevice.TryGetValue(d.DeviceInstanceId, out var devEntries);
            bool aligned = devEntries is not null && devEntries.All(e => e.Kind == PlanChangeKind.NoChange);

            string currentSummary = devEntries is null
                ? "Unchanged"
                : string.Join(", ", devEntries.Select(e => $"{e.Target.ValueName}={e.Current.FormatDisplay()}"));

            string recSummary = devEntries?.Any(e => e.Kind == PlanChangeKind.BlockedUnknownCurrent) == true
                ? "Blocked: unreadable current settings."
                : d.AssignedLogicalCpus.Count > 0
                ? $"MSI unchanged, Policy={d.Policy}, Prio={d.Priority}, CPUs=[{string.Join(",", d.AssignedLogicalCpus)}]"
                : $"MSI unchanged, Policy={d.Policy}, Prio={d.Priority}";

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
