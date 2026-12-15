using System.Globalization;
using Exovance.Core;
using Exovance.Windows;

namespace Exovance.Diagnostics.Cpu;

/// <summary>
/// Read-only &amp; transactional planning provider for HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\kernel\ReservedCpuSets.
/// Separates registry configuration from live GetSystemCpuSetInformation flags and enforces strict write guards.
/// </summary>
public sealed class ReservedCpuSetsProvider : IReservedCpuSetsProvider
{
    private readonly CpuTopologySnapshot _cpu;
    private readonly Func<StateValue> _readRegistry;

    public ReservedCpuSetsProvider(CpuTopologySnapshot cpu, Func<StateValue>? readRegistry = null)
    {
        _cpu = cpu ?? throw new ArgumentNullException(nameof(cpu));
        _readRegistry = readRegistry ?? (() => WindowsRegistryStateStore.ReadHklmValue(
            ReservedCpuSetsCodec.RegistryKeyPath,
            ReservedCpuSetsCodec.RegistryValueName));
    }

    public ReservedCpuSetSnapshot Read()
    {
        var raw = _readRegistry();
        return BuildSnapshot(_cpu, raw);
    }

    public static ReservedCpuSetSnapshot BuildSnapshot(CpuTopologySnapshot cpu, StateValue rawRegistryValue)
    {
        ArgumentNullException.ThrowIfNull(cpu);
        ArgumentNullException.ThrowIfNull(rawRegistryValue);

        var liveRealTime = cpu.LogicalCpus.Where(c => c.IsRealTime).Select(c => c.GlobalIndex).OrderBy(i => i).ToArray();
        var liveAllocated = cpu.LogicalCpus.Where(c => c.IsAllocated).Select(c => c.GlobalIndex).OrderBy(i => i).ToArray();
        var liveParked = cpu.LogicalCpus.Where(c => c.IsParked).Select(c => c.GlobalIndex).OrderBy(i => i).ToArray();

        bool multiGroup = cpu.IsMultiGroup || cpu.ProcessorGroupCount > 1 || cpu.TotalLogicalCount > 64;
        bool editable = ReservedCpuSetsGuard.CanEdit(cpu);
        string liveApiSource = ReservedCpuSetsGuard.HasLiveMapping(cpu)
            ? "GetSystemCpuSetInformation (live)"
            : "GetSystemCpuSetInformation (unavailable or incomplete)";
        const string unavailable = "Read-Only: CPU Set mapping could not be verified against Windows processor topology.";
        const string groups = "Read-Only: multiple processor groups are not supported.";

        if (rawRegistryValue.Kind == StateValueKind.Absent)
        {
            return new ReservedCpuSetSnapshot(
                ValueExists: false,
                OriginalValue: null,
                LogicalProcessors: Array.Empty<int>(),
                IsSupported: editable,
                RequiresRestart: false,
                Warning: editable ? null : multiGroup ? groups : unavailable,
                PhysicalCoreIds: Array.Empty<int>(),
                SmtPartnerProcessors: Array.Empty<int>(),
                OutOfRangeBitPositions: Array.Empty<int>(),
                LiveApiRealTimeProcessors: liveRealTime,
                LiveApiSystemAllocatedProcessors: liveAllocated,
                LiveApiParkedProcessors: liveParked,
                LiveApiSource: liveApiSource,
                RawStateKind: StateValueKind.Absent);
        }

        if (rawRegistryValue.Kind == StateValueKind.Unknown)
        {
            string reason = rawRegistryValue.UnknownReason ?? "Unreadable registry value.";
            bool accessDenied = reason.Contains("Access denied", StringComparison.OrdinalIgnoreCase) ||
                                reason.Contains("Unauthorized", StringComparison.OrdinalIgnoreCase);
            return new ReservedCpuSetSnapshot(
                ValueExists: !accessDenied,
                OriginalValue: null,
                LogicalProcessors: Array.Empty<int>(),
                IsSupported: false,
                RequiresRestart: false,
                Warning: $"Read-Only: {reason}",
                PhysicalCoreIds: Array.Empty<int>(),
                SmtPartnerProcessors: Array.Empty<int>(),
                OutOfRangeBitPositions: Array.Empty<int>(),
                LiveApiRealTimeProcessors: liveRealTime,
                LiveApiSystemAllocatedProcessors: liveAllocated,
                LiveApiParkedProcessors: liveParked,
                LiveApiSource: liveApiSource,
                RawStateKind: StateValueKind.Unknown,
                IsCorrupted: !accessDenied,
                IsAccessDenied: accessDenied);
        }

        if (rawRegistryValue.Kind != StateValueKind.Binary || rawRegistryValue.BinaryValue is null)
        {
            return new ReservedCpuSetSnapshot(
                ValueExists: true,
                OriginalValue: null,
                LogicalProcessors: Array.Empty<int>(),
                IsSupported: false,
                RequiresRestart: false,
                Warning: $"Read-Only: unexpected registry value type {rawRegistryValue.Kind} (expected REG_BINARY).",
                PhysicalCoreIds: Array.Empty<int>(),
                SmtPartnerProcessors: Array.Empty<int>(),
                OutOfRangeBitPositions: Array.Empty<int>(),
                LiveApiRealTimeProcessors: liveRealTime,
                LiveApiSystemAllocatedProcessors: liveAllocated,
                LiveApiParkedProcessors: liveParked,
                LiveApiSource: liveApiSource,
                RawStateKind: rawRegistryValue.Kind,
                IsCorrupted: true);
        }

        var originalBytes = rawRegistryValue.BinaryValue.ToArray();
        var decoded = ReservedCpuSetsCodec.Decode(originalBytes, cpu);

        var notes = new List<string>();
        bool corrupted = false;

        if (decoded.IsEmptyBinary)
        {
            corrupted = true;
            notes.Add("Read-Only: ReservedCpuSets exists as an empty 0-byte REG_BINARY value.");
        }
        else if (decoded.HasUnalignedLength)
        {
            corrupted = true;
            notes.Add($"Read-Only: ReservedCpuSets length ({originalBytes.Length} bytes) is not a multiple of 8-byte KAFFINITY slots.");
        }

        if (originalBytes.Length > Math.Max(1, cpu.ProcessorGroupCount) * 8)
        {
            corrupted = true;
            notes.Add($"Read-Only: ReservedCpuSets length ({originalBytes.Length} bytes) exceeds expected {Math.Max(1, cpu.ProcessorGroupCount) * 8} bytes for {cpu.ProcessorGroupCount} processor group(s).");
        }

        if (decoded.OutOfRangeBitPositions.Count > 0)
        {
            corrupted = true;
            notes.Add($"ReservedCpuSets contains bit(s) outside current CPU topology: [{string.Join(", ", decoded.OutOfRangeBitPositions)}].");
        }

        if (decoded.IsZeroMask)
        {
            notes.Add("ReservedCpuSets contains an all-zero mask (0 logical CPUs reserved). Clearing will delete the value cleanly.");
        }

        if (!editable) notes.Add(multiGroup ? groups : unavailable);
        var validation = ReservedCpuSetsGuard.Validate(cpu, rawRegistryValue);
        if (editable && !corrupted && !validation.IsValid) notes.Add(validation.ErrorMessage!);
        // Allocated and RealTime need not be caused by this key. A restart is tracked
        // via the boot identity and the last successful change, not by comparing flags.
        return new ReservedCpuSetSnapshot(
            ValueExists: true,
            OriginalValue: originalBytes,
            LogicalProcessors: decoded.LogicalProcessors,
            IsSupported: !corrupted && validation.IsValid,
            RequiresRestart: false,
            Warning: notes.Count > 0 ? string.Join(" ", notes) : null,
            PhysicalCoreIds: decoded.PhysicalCoreIds,
            SmtPartnerProcessors: decoded.SmtPartnerProcessors,
            OutOfRangeBitPositions: decoded.OutOfRangeBitPositions,
            LiveApiRealTimeProcessors: liveRealTime,
            LiveApiSystemAllocatedProcessors: liveAllocated,
            LiveApiParkedProcessors: liveParked,
            LiveApiSource: liveApiSource,
            RawStateKind: StateValueKind.Binary,
            IsEmptyBinary: decoded.IsEmptyBinary,
            IsZeroMask: decoded.IsZeroMask,
            IsCorrupted: corrupted);
    }

    public ReservedCpuSetPlan BuildPlan(ReservedCpuSetSnapshot current, IReadOnlyList<int> selectedProcessors)
    {
        ArgumentNullException.ThrowIfNull(current);
        ArgumentNullException.ThrowIfNull(selectedProcessors);

        var distinct = selectedProcessors.Distinct().OrderBy(i => i).ToArray();
        byte[]? proposedBytes = null;
        if (distinct.Length > 0 && distinct.All(i => _cpu.LogicalCpus.Any(c => c.GlobalIndex == i)))
        {
            proposedBytes = ReservedCpuSetsCodec.Encode(distinct, _cpu);
        }

        var proposedState = proposedBytes is null ? StateValue.Absent() : StateValue.Binary(proposedBytes);
        string reason = distinct.Length == 0
            ? "Clear ReservedCpuSets (delete registry value; requires Windows restart)."
            : $"Reserve {distinct.Length} logical CPU(s) [{ReservedCpuSetsCodec.FormatProcessorList(distinct)}] via ReservedCpuSets (experimental; requires Windows restart).";

        var target = ReservedCpuSetsCodec.CreateTarget();
        var currentStates = new Dictionary<string, StateValue>(StringComparer.Ordinal)
        {
            [target.CanonicalId] = current.ToRegistryStateValue()
        };

        var plan = PlanDiffEngine.Compute(
            Guid.NewGuid().ToString("N"),
            "ReservedCpuSets (Experimental)",
            currentStates,
            [new PlanIntent(target, proposedState, reason)]);

        // Preserve exact binary comparison when replacing e.g. an all-zero 8-byte REG_BINARY with Absent or vice versa.
        return new ReservedCpuSetPlan(
            current,
            distinct,
            proposedBytes,
            proposedState,
            RequiresRestart: plan.HasWork,
            reason,
            plan);
    }

    public ReservedCpuSetValidationResult Validate(ReservedCpuSetPlan plan)
    {
        ArgumentNullException.ThrowIfNull(plan);

        var errors = new List<string>();
        var warnings = new List<string>();

        var check = ReservedCpuSetsGuard.Validate(_cpu, plan.ProposedStateValue);
        if (!check.IsValid) errors.Add(check.ErrorMessage!);

        if (!plan.Current.IsSupported)
        {
            errors.Add(plan.Current.Warning ?? "Current ReservedCpuSets state is unsupported or unreadable; writing is blocked (Read-Only).");
        }

        var byGlobal = _cpu.LogicalCpus.ToDictionary(c => c.GlobalIndex);
        foreach (int idx in plan.SelectedLogicalProcessors)
        {
            if (!byGlobal.TryGetValue(idx, out var lp))
            {
                errors.Add($"Selected logical processor CPU {idx} does not exist in the current topology.");
            }
            else if (lp.Group != 0)
            {
                errors.Add($"CPU {idx} belongs to Processor Group {lp.Group}; only verified Group 0 single-group configurations allow writes.");
            }
        }

        if (plan.SelectedLogicalProcessors.Count > 0)
        {
            if (plan.SelectedLogicalProcessors.Count >= _cpu.TotalLogicalCount)
            {
                errors.Add("Cannot reserve all available logical processors. Windows requires unreserved cores for system threads and interrupts.");
            }

            var reservedPhysCores = plan.SelectedLogicalProcessors
                .Where(byGlobal.ContainsKey)
                .Select(i => byGlobal[i].PhysicalCoreId)
                .Distinct()
                .ToHashSet();

            if (reservedPhysCores.Count >= _cpu.TotalPhysicalCores)
            {
                errors.Add("Cannot reserve all physical CPU cores. At least one complete physical core must remain unreserved for the Windows scheduler.");
            }

            if (plan.SelectedLogicalProcessors.Contains(0))
            {
                warnings.Add("Reserving CPU 0 is discouraged: Windows system timers, boot interrupts, and default DPCs rely heavily on CPU 0.");
            }

            // Warn on asymmetric SMT reservation (only one hyperthread of a physical core reserved)
            var selectedSet = plan.SelectedLogicalProcessors.ToHashSet();
            var splitSmtCores = plan.SelectedLogicalProcessors
                .Where(byGlobal.ContainsKey)
                .Select(i => byGlobal[i])
                .Where(lp => lp.SmtPartnerGlobalIndex is int partner && !selectedSet.Contains(partner))
                .Select(lp => lp.PhysicalCoreId)
                .Distinct()
                .OrderBy(p => p)
                .ToArray();

            if (splitSmtCores.Length > 0)
            {
                warnings.Add($"Asymmetric SMT reservation on physical core(s) #{string.Join(", #", splitSmtCores)}: reserving only one SMT thread leaves its sibling unreserved on the same execution core.");
            }

            if (plan.ProposedBytes is null || plan.ProposedBytes.Length != 8)
            {
                errors.Add($"Encoded ReservedCpuSets payload must be an 8-byte REG_BINARY mask on verified single-group systems (got {plan.ProposedBytes?.Length ?? 0} bytes).");
            }
        }

        if (plan.RequiresRestart)
        {
            warnings.Add("Changes to ReservedCpuSets take effect only after restarting Windows. Standard Windows editions may not expose RealTime flags in GetSystemCpuSetInformation.");
        }

        return errors.Count > 0
            ? ReservedCpuSetValidationResult.Fail(errors, warnings)
            : ReservedCpuSetValidationResult.Ok(warnings);
    }

}
