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

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        WriteIndented = true,
        Converters = { new JsonStringEnumConverter() }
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
                continue;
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

        if (!string.Equals(doc.SchemaVersion, CurrentSchemaVersion, StringComparison.Ordinal))
        {
            throw new InvalidDataException($"Unsupported backup schema '{doc.SchemaVersion}'. Expected '{CurrentSchemaVersion}'.");
        }

        return doc;
    }

    public static ExecutionPlan BuildRestorePlan(
        BackupSnapshotDocument backup,
        IStateStore liveStore)
    {
        ArgumentNullException.ThrowIfNull(backup);
        ArgumentNullException.ThrowIfNull(liveStore);

        var currentMap = new Dictionary<string, StateValue>(StringComparer.Ordinal);
        var intents = new List<PlanIntent>(backup.Entries.Count);

        foreach (var dto in backup.Entries)
        {
            var target = new SettingTarget(
                dto.DeviceInstanceId,
                dto.KeyPath,
                dto.ValueName,
                dto.OperationKind,
                dto.GroupNumber);

            currentMap[target.CanonicalId] = liveStore.Read(target);

            var desired = dto.ValueKind switch
            {
                StateValueKind.Absent => StateValue.Absent(),
                StateValueKind.Dword => StateValue.Dword(dto.DwordValue ?? 0),
                StateValueKind.Qword => StateValue.Qword(dto.QwordValue ?? 0),
                StateValueKind.Binary => StateValue.Binary(
                    string.IsNullOrEmpty(dto.BinaryBase64) ? Array.Empty<byte>() : Convert.FromBase64String(dto.BinaryBase64)),
                StateValueKind.Text => StateValue.Text(dto.StringValue ?? string.Empty),
                _ => throw new InvalidDataException($"Backup entry '{target.CanonicalId}' contains invalid kind '{dto.ValueKind}'.")
            };

            intents.Add(new PlanIntent(target, desired, $"Restore from backup '{backup.Label}' ({backup.SnapshotId[..8]})."));
        }

        return PlanDiffEngine.Compute(
            Guid.NewGuid().ToString("N"),
            $"Restore: {backup.Label}",
            currentMap,
            intents);
    }
}
