namespace Exovance.Core;

public enum OperationKind
{
    RegistryValue,
    WmiPowerSaving,
    NetworkRssValue,
    KernelReservedCpuSets,
    DriverBaselineGuard
}

public sealed record SettingTarget
{
    public string DeviceInstanceId { get; }
    public string KeyPath { get; }
    public string ValueName { get; }
    public OperationKind OperationKind { get; }
    public int GroupNumber { get; }

    public SettingTarget(
        string deviceInstanceId,
        string keyPath,
        string valueName,
        OperationKind operationKind = OperationKind.RegistryValue,
        int groupNumber = 0)
    {
        DeviceInstanceId = (deviceInstanceId ?? string.Empty).Trim().ToUpperInvariant();
        KeyPath = (keyPath ?? string.Empty).Trim();
        ValueName = (valueName ?? string.Empty).Trim();
        OperationKind = operationKind;
        GroupNumber = groupNumber;
    }

    public string CanonicalId => $"{OperationKind}|{DeviceInstanceId}|{KeyPath.ToUpperInvariant()}|{ValueName.ToUpperInvariant()}|G{GroupNumber}";
}

public sealed record PlanIntent(
    SettingTarget Target,
    StateValue DesiredValue,
    string Reason);

public enum PlanChangeKind
{
    NoChange,
    Create,
    Update,
    Delete,
    BlockedUnknownCurrent
}

public sealed record PlanDiffEntry(
    SettingTarget Target,
    StateValue Current,
    StateValue Proposed,
    PlanChangeKind Kind,
    string Reason)
{
    public bool RequiresWrite => Kind is PlanChangeKind.Create or PlanChangeKind.Update or PlanChangeKind.Delete;
}

public sealed record ExecutionPlan(
    string SnapshotId,
    string ProfileName,
    DateTimeOffset CreatedAtUtc,
    IReadOnlyList<PlanDiffEntry> Entries)
{
    public int ActualChangesCount => Entries.Count(e => e.RequiresWrite);
    public int NoOpCount => Entries.Count(e => e.Kind == PlanChangeKind.NoChange);
    public int BlockedCount => Entries.Count(e => e.Kind == PlanChangeKind.BlockedUnknownCurrent);
    public bool HasWork => ActualChangesCount > 0;
}

public static class PlanDiffEngine
{
    public static ExecutionPlan Compute(
        string snapshotId,
        string profileName,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId,
        IReadOnlyList<PlanIntent> intents)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(snapshotId);
        ArgumentException.ThrowIfNullOrWhiteSpace(profileName);
        ArgumentNullException.ThrowIfNull(currentStatesByCanonicalId);
        ArgumentNullException.ThrowIfNull(intents);

        var deduplicated = new Dictionary<string, PlanIntent>(StringComparer.Ordinal);
        foreach (var intent in intents)
        {
            if (intent.DesiredValue.Kind == StateValueKind.Unknown)
            {
                throw new ArgumentException($"Desired value cannot be Unknown for target '{intent.Target.CanonicalId}'.", nameof(intents));
            }

            if (string.IsNullOrWhiteSpace(intent.Reason))
            {
                throw new ArgumentException($"Intent must provide a non-empty Reason for target '{intent.Target.CanonicalId}'.", nameof(intents));
            }

            deduplicated[intent.Target.CanonicalId] = intent;
        }

        var entries = new List<PlanDiffEntry>(deduplicated.Count);
        foreach (var (canonicalId, intent) in deduplicated.OrderBy(kv => kv.Key, StringComparer.Ordinal))
        {
            var current = currentStatesByCanonicalId.TryGetValue(canonicalId, out var existing)
                ? existing
                : StateValue.Absent();

            PlanChangeKind kind;
            if (current.Kind == StateValueKind.Unknown)
            {
                kind = PlanChangeKind.BlockedUnknownCurrent;
            }
            else if (current.Equals(intent.DesiredValue))
            {
                kind = PlanChangeKind.NoChange;
            }
            else if (current.Kind == StateValueKind.Absent && intent.DesiredValue.Kind != StateValueKind.Absent)
            {
                kind = PlanChangeKind.Create;
            }
            else if (current.Kind != StateValueKind.Absent && intent.DesiredValue.Kind == StateValueKind.Absent)
            {
                kind = PlanChangeKind.Delete;
            }
            else
            {
                kind = PlanChangeKind.Update;
            }

            entries.Add(new PlanDiffEntry(intent.Target, current, intent.DesiredValue, kind, intent.Reason.Trim()));
        }

        return new ExecutionPlan(snapshotId, profileName.Trim(), DateTimeOffset.UtcNow, entries);
    }
}
