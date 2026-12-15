using System.Text.Json;
using System.Text.Json.Serialization;
using Exovance.Core;

namespace Exovance.Recovery;

public sealed record BackupEntryDto(
    string DeviceInstanceId,
    string KeyPath,
    string ValueName,
    OperationKind OperationKind,
    int GroupNumber,
    StateValueKind ValueKind,
    uint? DwordValue,
    ulong? QwordValue,
    string? BinaryBase64,
    string? StringValue);

public sealed record BackupSnapshotDocument(
    string SchemaVersion,
    string SnapshotId,
    DateTimeOffset CapturedAtUtc,
    string Label,
    IReadOnlyList<BackupEntryDto> Entries);

public static class BackupSnapshotSerializer
{
    public const string CurrentSchemaVersion = "exovance-dt-backup-v3";
    private static readonly HashSet<string> SupportedSchemas = new(StringComparer.Ordinal)
    {
        "exovance-dt-backup-v1",
        "exovance-dt-backup-v2",
        "exovance-dt-backup-v3"
    };

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        WriteIndented = true,
        RespectRequiredConstructorParameters = true,
        RespectNullableAnnotations = true,
        AllowDuplicateProperties = false,
        UnmappedMemberHandling = JsonUnmappedMemberHandling.Disallow,
        Converters = { new JsonStringEnumConverter(allowIntegerValues: false) }
    };

    public static BackupSnapshotDocument Capture(
        string label,
        IReadOnlyList<SettingTarget> targets,
        IStateStore store)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(label);
        ArgumentNullException.ThrowIfNull(targets);
        ArgumentNullException.ThrowIfNull(store);

        var items = new List<BackupEntryDto>(targets.Count);
        foreach (var target in targets.DistinctBy(t => t.CanonicalId))
        {
            var val = store.Read(target);
            if (val.Kind == StateValueKind.Unknown)
            {
                throw new InvalidDataException($"Incomplete backup: {target.CanonicalId} could not be read. {val.UnknownReason}");
            }

            items.Add(new BackupEntryDto(
                target.DeviceInstanceId,
                target.KeyPath,
                target.ValueName,
                target.OperationKind,
                target.GroupNumber,
                val.Kind,
                val.DwordValue,
                val.QwordValue,
                val.BinaryValue is null ? null : Convert.ToBase64String(val.BinaryValue),
                val.StringValue));
        }

        return new BackupSnapshotDocument(
            CurrentSchemaVersion,
            Guid.NewGuid().ToString("N"),
            DateTimeOffset.UtcNow,
            label.Trim(),
            items);
    }

    public static string Serialize(BackupSnapshotDocument doc)
    {
        ArgumentNullException.ThrowIfNull(doc);
        return JsonSerializer.Serialize(doc, JsonOptions);
    }

    public static BackupSnapshotDocument Deserialize(string json)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(json);
        var doc = JsonSerializer.Deserialize<BackupSnapshotDocument>(json, JsonOptions)
                  ?? throw new InvalidDataException("Backup JSON deserialized to null.");

        ValidateHeader(doc);
        return doc;
    }

    private static void ValidateHeader(BackupSnapshotDocument doc)
    {
        if (string.IsNullOrWhiteSpace(doc.SchemaVersion) ||
            !SupportedSchemas.Contains(doc.SchemaVersion) ||
            !Guid.TryParseExact(doc.SnapshotId, "N", out _) ||
            string.IsNullOrWhiteSpace(doc.Label) || doc.Entries is null)
            throw new InvalidDataException("Invalid backup schema, snapshot ID, label or entries.");
    }

    private static StateValue ReadValue(BackupEntryDto dto)
    {
        int fields = (dto.DwordValue.HasValue ? 1 : 0) + (dto.QwordValue.HasValue ? 1 : 0) +
                     (dto.BinaryBase64 is null ? 0 : 1) + (dto.StringValue is null ? 0 : 1);
        if (fields <= 1)
        {
            switch (dto.ValueKind)
            {
                case StateValueKind.Absent when fields == 0: return StateValue.Absent();
                case StateValueKind.Dword when dto.DwordValue is uint dw: return StateValue.Dword(dw);
                case StateValueKind.Qword when dto.QwordValue is ulong qw: return StateValue.Qword(qw);
                case StateValueKind.Text when dto.StringValue is string str: return StateValue.Text(str);
                case StateValueKind.Binary when dto.BinaryBase64 is string encoded:
                    try
                    {
                        return StateValue.Binary(Convert.FromBase64String(encoded));
                    }
                    catch (FormatException ex)
                    {
                        throw new InvalidDataException($"Corrupted Base64 binary payload for '{dto.ValueName}'.", ex);
                    }
            }
        }
        throw new InvalidDataException($"Missing or inconsistent {dto.ValueKind} payload for '{dto.ValueName}'.");
    }

    public static ExecutionPlan BuildRestorePlan(
        BackupSnapshotDocument backup,
        IStateStore liveStore)
    {
        ArgumentNullException.ThrowIfNull(backup);
        ArgumentNullException.ThrowIfNull(liveStore);

        ValidateHeader(backup);
        var currentMap = new Dictionary<string, StateValue>(StringComparer.Ordinal);
        var intents = new List<PlanIntent>(backup.Entries.Count);

        foreach (var dto in backup.Entries)
        {
            if (dto is null || string.IsNullOrWhiteSpace(dto.DeviceInstanceId) ||
                string.IsNullOrWhiteSpace(dto.KeyPath) || string.IsNullOrWhiteSpace(dto.ValueName) ||
                !Enum.IsDefined(dto.OperationKind) || dto.GroupNumber != 0)
                throw new InvalidDataException("Invalid backup entry or unsupported processor group.");

            var target = new SettingTarget(
                dto.DeviceInstanceId,
                dto.KeyPath,
                dto.ValueName,
                dto.OperationKind,
                dto.GroupNumber);

            if (currentMap.ContainsKey(target.CanonicalId))
                throw new InvalidDataException($"Duplicate backup target '{target.CanonicalId}'.");

            var desired = ReadValue(dto);
            if (liveStore is WindowsLiveStateStore && !WindowsLiveStateStore.SupportsValue(target, desired))
                throw new InvalidDataException($"Unsupported payload for '{target.CanonicalId}'.");
            var current = liveStore.Read(target);
            if (current.Kind == StateValueKind.Unknown)
                throw new InvalidDataException($"Cannot restore '{target.CanonicalId}': {current.UnknownReason}");
            currentMap.Add(target.CanonicalId, current);

            intents.Add(new PlanIntent(target, desired, $"Restore from backup '{backup.Label}' ({backup.SnapshotId[..8]})."));
        }

        var plan = PlanDiffEngine.Compute(
            Guid.NewGuid().ToString("N"),
            $"Restore: {backup.Label}",
            currentMap,
            intents);

        // Equal 32- and 64-bit masks are interchangeable for planning only.
        // Restore the original REG_BINARY length, even when the numeric mask matches.
        return plan with
        {
            Entries = plan.Entries.Select(e =>
                e.Kind == PlanChangeKind.NoChange && e.Current.Kind == StateValueKind.Binary &&
                e.Current.BinaryValue?.Length != e.Proposed.BinaryValue?.Length
                    ? e with { Kind = PlanChangeKind.Update, Reason = $"{e.Reason} Restore binary length ({e.Current.BinaryValue?.Length} → {e.Proposed.BinaryValue?.Length} bytes)." }
                    : e).ToArray()
        };
    }
}
