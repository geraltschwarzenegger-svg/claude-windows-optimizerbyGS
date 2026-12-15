using System.Security.Cryptography;
using System.Text;
using System.Text.Json;
using Exovance.Core;

namespace Exovance.Recovery;

// History is advisory only. Hashes can be compared with the next scan but cannot
// supply a registry path or a value to write. Backups are kept separately.
public sealed record ChangeRecord(DateTimeOffset Utc, string Profile, string Boot,
    Dictionary<string, string> Expected, string[] Changes)
{
    internal static string Hash(string value) => Convert.ToHexString(SHA256.HashData(Encoding.UTF8.GetBytes(value)));

    public (int Match, int Changed, int Missing) Compare(IReadOnlyDictionary<string, StateValue> current)
    {
        int match = 0, changed = 0;
        foreach (var (key, value) in current)
        {
            if (value.Kind == StateValueKind.Unknown || !Expected.TryGetValue(Hash(key), out var expected)) continue;
            if (Hash(value.FormatDisplay()) == expected) match++;
            else changed++;
        }
        return (match, changed, Expected.Count - match - changed);
    }

    public static ChangeRecord? FromResult(ExecutionPlan plan, TransactionApplyResult result, string boot)
    {
        ArgumentNullException.ThrowIfNull(plan);
        ArgumentNullException.ThrowIfNull(result);
        if (result.Status != ApplyStatus.Succeeded || result.AppliedCount <= 0 ||
            result.PlanSnapshotId != plan.SnapshotId || result.AppliedCount != plan.ActualChangesCount ||
            result.AppliedSteps.Any(s => !s.ReadbackVerified)) return null;
        string profile = plan.ProfileName.StartsWith("Restore:", StringComparison.Ordinal) ? "Restore" : plan.ProfileName;
        var changes = result.AppliedSteps.Select(s =>
            $"{Hash(s.Target.DeviceInstanceId)[..8]}  {s.Target.ValueName}  {s.PreviousValue.FormatDisplay()} → {s.WrittenValue.FormatDisplay()}").ToArray();
        return new(DateTimeOffset.UtcNow, profile, boot,
            plan.Entries.ToDictionary(e => Hash(e.Target.CanonicalId),
                e => Hash((e.RequiresWrite ? e.Proposed : e.Current).FormatDisplay()), StringComparer.Ordinal), changes);
    }
}

public static class ChangeHistory
{
    private static readonly string Folder = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "Exovance", "DeviceTweaker");
    private static readonly string FileName = Path.Combine(Folder, "history.json");

    public static string BootId()
    {
        try
        {
            if (Microsoft.Win32.Registry.GetValue(@"HKEY_LOCAL_MACHINE\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters",
                "BootId", null) is int id) return $"boot-{id}";
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or System.Security.SecurityException) { }
        return string.Empty;
    }

    public static bool NeedsRestart(ChangeRecord? record, string boot, DateTimeOffset now, TimeSpan uptime) =>
        record is not null && (boot.Length > 0 && record.Boot.Length > 0
            ? record.Boot.Equals(boot, StringComparison.Ordinal)
            : record.Utc >= now - uptime - TimeSpan.FromSeconds(2));

    public static ChangeRecord[] Load()
    {
        try
        {
            if (!File.Exists(FileName) || new FileInfo(FileName).Length > 4_194_304) return [];
            var entries = JsonSerializer.Deserialize<ChangeRecord[]>(File.ReadAllText(FileName));
            return entries?.Where(r => r is { Profile: not null, Boot: not null, Changes: not null, Expected.Count: > 0 })
                .Take(25).ToArray() ?? [];
        }
        catch (Exception ex) when (ex is IOException or JsonException or UnauthorizedAccessException) { return []; }
    }

    public static void Save(ChangeRecord[] entries)
    {
        Directory.CreateDirectory(Folder);
        string temporary = Path.Combine(Folder, Path.GetRandomFileName());
        try
        {
            File.WriteAllText(temporary, JsonSerializer.Serialize(entries));
            File.Move(temporary, FileName, overwrite: true);
        }
        finally { File.Delete(temporary); }
    }
}
