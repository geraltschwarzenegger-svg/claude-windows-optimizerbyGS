using System.Text;

namespace Exovance.Diagnostics;

public static class ReportComparison
{
    public static string Compare(string previous, string current)
    {
        ArgumentNullException.ThrowIfNull(previous);
        ArgumentNullException.ThrowIfNull(current);
        if (!previous.TrimStart().StartsWith("=== EXOVANCE DEVICE TWEAKER ", StringComparison.Ordinal))
            throw new InvalidDataException("Select an Exovance diagnostics report (.txt).");
        var result = new StringBuilder();
        var before = Lines(previous);
        var after = Lines(current);
        foreach (string key in before.Keys.Union(after.Keys, StringComparer.Ordinal))
        {
            int delta = after.GetValueOrDefault(key) - before.GetValueOrDefault(key);
            if (delta != 0) result.Append(delta > 0 ? "+ " : "− ").AppendLine(key);
        }
        return result.Length == 0 ? "=" : result.ToString();
    }

    private static Dictionary<string, int> Lines(string text)
    {
        using var reader = new StringReader(text);
        var result = new Dictionary<string, int>(StringComparer.Ordinal);
        string context = "";
        while (reader.ReadLine() is { } line)
        {
            if (line.StartsWith("=== ", StringComparison.Ordinal) || line.StartsWith("Captured UTC", StringComparison.Ordinal)
                || string.IsNullOrWhiteSpace(line)) continue;
            if (line.StartsWith("--- ", StringComparison.Ordinal)) context = "";
            if (line.StartsWith('[') || line.StartsWith("PCI ", StringComparison.Ordinal)) context = line;
            string key = line.StartsWith(' ') ? context + "   " + line.Trim() : line;
            result[key] = result.GetValueOrDefault(key) + 1;
        }
        return result;
    }
}
