using System.Globalization;

namespace Exovance.Core;

public sealed record ReservedCpuSetDecodeResult(
    IReadOnlyList<int> LogicalProcessors,
    IReadOnlyList<int> PhysicalCoreIds,
    IReadOnlyList<int> SmtPartnerProcessors,
    IReadOnlyList<int> OutOfRangeBitPositions,
    bool IsEmptyBinary,
    bool IsZeroMask,
    bool HasUnalignedLength);

public sealed record ReservedCpuSetSnapshot(
    bool ValueExists,
    byte[]? OriginalValue,
    IReadOnlyList<int> LogicalProcessors,
    bool IsSupported,
    bool RequiresRestart,
    string? Warning,
    IReadOnlyList<int>? PhysicalCoreIds = null,
    IReadOnlyList<int>? SmtPartnerProcessors = null,
    IReadOnlyList<int>? OutOfRangeBitPositions = null,
    IReadOnlyList<int>? LiveApiRealTimeProcessors = null,
    IReadOnlyList<int>? LiveApiSystemAllocatedProcessors = null,
    IReadOnlyList<int>? LiveApiParkedProcessors = null,
    string RegistrySource = @"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\kernel\ReservedCpuSets",
    string LiveApiSource = "GetSystemCpuSetInformation",
    StateValueKind RawStateKind = StateValueKind.Absent,
    bool IsEmptyBinary = false,
    bool IsZeroMask = false,
    bool IsCorrupted = false,
    bool IsAccessDenied = false)
{
    public string RawHexDisplay => RawStateKind == StateValueKind.Unknown ? "<Unknown>" : !ValueExists
        ? "<Absent>"
        : OriginalValue is null
            ? $"<{RawStateKind}>"
            : OriginalValue.Length == 0
                ? "<Empty REG_BINARY (0 bytes)>"
                : Convert.ToHexString(OriginalValue);

    public IReadOnlyList<int> EffectivePhysicalCoreIds => PhysicalCoreIds ?? Array.Empty<int>();
    public IReadOnlyList<int> EffectiveSmtPartners => SmtPartnerProcessors ?? Array.Empty<int>();
    public IReadOnlyList<int> EffectiveOutOfRangeBits => OutOfRangeBitPositions ?? Array.Empty<int>();
    public IReadOnlyList<int> EffectiveLiveRealTime => LiveApiRealTimeProcessors ?? Array.Empty<int>();
    public IReadOnlyList<int> EffectiveLiveAllocated => LiveApiSystemAllocatedProcessors ?? Array.Empty<int>();
    public IReadOnlyList<int> EffectiveLiveParked => LiveApiParkedProcessors ?? Array.Empty<int>();

    public StateValue ToRegistryStateValue() => RawStateKind == StateValueKind.Unknown
        ? StateValue.Unknown(Warning ?? "Cannot read ReservedCpuSets.")
        : !ValueExists
        ? StateValue.Absent()
        : RawStateKind == StateValueKind.Binary && OriginalValue is not null
            ? StateValue.Binary(OriginalValue)
            : StateValue.Unknown(Warning ?? "ReservedCpuSets is unreadable or has an unsupported registry type.");
}

public sealed record ReservedCpuSetValidationResult(
    bool IsValid,
    IReadOnlyList<string> Errors,
    IReadOnlyList<string> Warnings)
{
    public static ReservedCpuSetValidationResult Ok(IReadOnlyList<string>? warnings = null) =>
        new(true, Array.Empty<string>(), warnings ?? Array.Empty<string>());

    public static ReservedCpuSetValidationResult Fail(IReadOnlyList<string> errors, IReadOnlyList<string>? warnings = null) =>
        new(false, errors, warnings ?? Array.Empty<string>());
}

public sealed record ReservedCpuSetPlan(
    ReservedCpuSetSnapshot Current,
    IReadOnlyList<int> SelectedLogicalProcessors,
    byte[]? ProposedBytes,
    StateValue ProposedStateValue,
    bool RequiresRestart,
    string Reason,
    ExecutionPlan? ExecutionPlan = null);

public interface IReservedCpuSetsProvider
{
    ReservedCpuSetSnapshot Read();
    ReservedCpuSetValidationResult Validate(ReservedCpuSetPlan plan);
    ReservedCpuSetPlan BuildPlan(ReservedCpuSetSnapshot current, IReadOnlyList<int> selectedProcessors);
}

public static class ReservedCpuSetsCodec
{
    public const string RegistryKeyPath = @"SYSTEM\CurrentControlSet\Control\Session Manager\kernel";
    public const string RegistryValueName = "ReservedCpuSets";
    public const string CanonicalDeviceId = @"SYSTEM\KERNEL";

    public static SettingTarget CreateTarget() =>
        new(CanonicalDeviceId, RegistryKeyPath, RegistryValueName, OperationKind.KernelReservedCpuSets, groupNumber: 0);

    /// <summary>
    /// Decodes a Windows REG_BINARY ReservedCpuSets mask using 8-byte (64-bit) little-endian KAFFINITY slots per Processor Group.
    /// Strictly maps (Group, IndexInGroup) to LogicalCpuInfo.GlobalIndex and never conflates Windows CPU Set ID with logical processor index.
    /// </summary>
    public static ReservedCpuSetDecodeResult Decode(byte[]? rawBytes, CpuTopologySnapshot cpu)
    {
        ArgumentNullException.ThrowIfNull(cpu);

        if (rawBytes is null)
        {
            return new ReservedCpuSetDecodeResult(
                Array.Empty<int>(), Array.Empty<int>(), Array.Empty<int>(), Array.Empty<int>(),
                IsEmptyBinary: false, IsZeroMask: false, HasUnalignedLength: false);
        }

        if (rawBytes.Length == 0)
        {
            return new ReservedCpuSetDecodeResult(
                Array.Empty<int>(), Array.Empty<int>(), Array.Empty<int>(), Array.Empty<int>(),
                IsEmptyBinary: true, IsZeroMask: false, HasUnalignedLength: true);
        }

        bool unaligned = (rawBytes.Length % 8) != 0;
        var byGroupAndIndex = new Dictionary<(int Group, int Index), LogicalCpuInfo>(cpu.LogicalCpus.Count);
        foreach (var lp in cpu.LogicalCpus)
        {
            byGroupAndIndex[(lp.Group, lp.IndexInGroup)] = lp;
        }

        var logical = new List<int>();
        var physCores = new HashSet<int>();
        var smtPartners = new HashSet<int>();
        var outOfRange = new List<int>();
        bool anyBitSet = false;

        for (int byteIdx = 0; byteIdx < rawBytes.Length; byteIdx++)
        {
            byte b = rawBytes[byteIdx];
            if (b == 0) continue;

            int group = byteIdx / 8;
            int byteInGroup = byteIdx % 8;
            for (int bit = 0; bit < 8; bit++)
            {
                if ((b & (1 << bit)) == 0) continue;
                anyBitSet = true;
                int indexInGroup = (byteInGroup * 8) + bit;
                if (byGroupAndIndex.TryGetValue((group, indexInGroup), out var info))
                {
                    logical.Add(info.GlobalIndex);
                    physCores.Add(info.PhysicalCoreId);
                    if (info.SmtPartnerGlobalIndex is int partner)
                    {
                        smtPartners.Add(partner);
                    }
                }
                else
                {
                    outOfRange.Add((group * 64) + indexInGroup);
                }
            }
        }

        logical.Sort();
        var logicalSet = logical.ToHashSet();
        var orderedPartners = smtPartners.Where(p => !logicalSet.Contains(p)).OrderBy(p => p).ToArray();
        var orderedPhys = physCores.OrderBy(p => p).ToArray();
        outOfRange.Sort();

        return new ReservedCpuSetDecodeResult(
            logical,
            orderedPhys,
            orderedPartners,
            outOfRange,
            IsEmptyBinary: false,
            IsZeroMask: !anyBitSet,
            HasUnalignedLength: unaligned);
    }

    /// <summary>
    /// Encodes selected global logical processor indices into an 8-byte-aligned little-endian REG_BINARY per Processor Group.
    /// Returns null when the selection is empty (indicating the registry value should be deleted cleanly).
    /// </summary>
    public static byte[]? Encode(IReadOnlyList<int> selectedGlobalLogicalProcessors, CpuTopologySnapshot cpu)
    {
        ArgumentNullException.ThrowIfNull(selectedGlobalLogicalProcessors);
        ArgumentNullException.ThrowIfNull(cpu);

        if (selectedGlobalLogicalProcessors.Count == 0)
        {
            return null;
        }

        var byGlobal = cpu.LogicalCpus.ToDictionary(c => c.GlobalIndex);
        int groupCount = Math.Max(1, cpu.ProcessorGroupCount);
        int maxGroup = groupCount - 1;

        foreach (int globalIdx in selectedGlobalLogicalProcessors)
        {
            if (!byGlobal.TryGetValue(globalIdx, out var lp))
            {
                throw new ArgumentOutOfRangeException(
                    nameof(selectedGlobalLogicalProcessors),
                    $"Logical processor index {globalIdx} does not exist in CPU topology ({cpu.TotalLogicalCount} logical CPUs).");
            }

            if (lp.Group < 0 || lp.IndexInGroup is < 0 or >= 64)
            {
                throw new ArgumentOutOfRangeException(
                    nameof(selectedGlobalLogicalProcessors),
                    $"Logical processor {globalIdx} has invalid group/index ({lp.Group}, {lp.IndexInGroup}).");
            }

            if (lp.Group > maxGroup)
            {
                maxGroup = lp.Group;
            }
        }

        var bytes = new byte[(maxGroup + 1) * 8];
        foreach (int globalIdx in selectedGlobalLogicalProcessors.Distinct())
        {
            var lp = byGlobal[globalIdx];
            int byteOffset = (lp.Group * 8) + (lp.IndexInGroup / 8);
            int bitOffset = lp.IndexInGroup % 8;
            bytes[byteOffset] |= (byte)(1 << bitOffset);
        }

        return bytes;
    }

    public static string FormatProcessorList(IReadOnlyList<int> logicalIndices) =>
        logicalIndices.Count == 0
            ? "None"
            : string.Join(", ", logicalIndices.OrderBy(i => i).Select(i => $"CPU {i.ToString(CultureInfo.InvariantCulture)}"));
}

// CPU Set IDs are opaque. Only validated group-0 processor indices can be used as bits.
// A complete API mapping permits an experimental registry edit, not a claim that the
// scheduler on this edition of Windows honours the registry value.
public static class ReservedCpuSetsGuard
{
    public static bool HasLiveMapping(CpuTopologySnapshot cpu) =>
        cpu.CpuSetTopologyVerified && cpu.LogicalCpus.Count == cpu.TotalLogicalCount &&
        cpu.TotalLogicalCount > 0 && cpu.LogicalCpus.All(c => c.CpuSetId != 0) &&
        cpu.LogicalCpus.Select(c => c.CpuSetId).Distinct().Count() == cpu.TotalLogicalCount;

    public static bool CanEdit(CpuTopologySnapshot? cpu) =>
        cpu is { IsMultiGroup: false, ProcessorGroupCount: 1, TotalLogicalCount: > 1 and <= 64,
            TotalPhysicalCores: > 1, TopologySource: not "Environment.ProcessorCount fallback" } &&
        cpu.TotalLogicalCount == cpu.Group0LogicalCount && HasLiveMapping(cpu) &&
        cpu.LogicalCpus.Select(c => c.PhysicalCoreId).Distinct().Count() == cpu.TotalPhysicalCores &&
        cpu.LogicalCpus.Select((c, i) => c.Group == 0 && c.IndexInGroup == i && c.GlobalIndex == i).All(b => b);

    public static ValidationResult Validate(CpuTopologySnapshot? cpu, StateValue value)
    {
        ArgumentNullException.ThrowIfNull(value);
        if (cpu is null || !CanEdit(cpu))
            return ValidationResult.Fail("ReservedCpuSets is read-only. A verified single-group CPU topology is required.");
        if (value.Kind == StateValueKind.Absent) return ValidationResult.Ok();
        if (value.Kind != StateValueKind.Binary || value.BinaryValue is not { Length: 8 } bytes)
            return ValidationResult.Fail("ReservedCpuSets requires an 8-byte REG_BINARY value.");
        var decoded = ReservedCpuSetsCodec.Decode(bytes, cpu);
        if (decoded.OutOfRangeBitPositions.Count > 0)
            return ValidationResult.Fail("ReservedCpuSets references CPUs outside the current topology.");
        if (decoded.PhysicalCoreIds.Count >= cpu.TotalPhysicalCores)
            return ValidationResult.Fail("ReservedCpuSets must leave at least one complete physical core available.");
        return ValidationResult.Ok();
    }
}
