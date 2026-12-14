namespace Exovance.DpiLab;

// Illustrative canonical values for a read-only comparison. Never use as registry input.
// A missing setting and a present value such as DWORD 0 are intentionally distinct.
internal enum Reading { Absent, Present, Unknown }
internal readonly record struct Value(Reading State, string Kind = "", string Data = "");
internal readonly record struct Field(string InstanceId, string Scope, string Name)
{
    internal Field Canonical()
    {
        if (string.IsNullOrWhiteSpace(InstanceId) || string.IsNullOrWhiteSpace(Scope) ||
            string.IsNullOrWhiteSpace(Name))
            throw new InvalidOperationException("Missing identity.");
        return new(InstanceId.ToUpperInvariant(), Scope.ToUpperInvariant(), Name.ToUpperInvariant());
    }
}

internal readonly record struct Intent(Field Field, Value Expected, Value Desired, string Reason);
internal readonly record struct Difference(Field Field, Value Before, Value Auto, Value Compact);

internal static class PlanDiff
{
    internal static Difference[] Compare(IEnumerable<Intent> auto, IEnumerable<Intent> compact)
    {
        var a = Index(auto);
        var b = Index(compact);
        var output = new List<Difference>();
        foreach (Field k in a.Keys.Union(b.Keys).OrderBy(f => f.InstanceId, StringComparer.Ordinal)
                     .ThenBy(f => f.Scope, StringComparer.Ordinal).ThenBy(f => f.Name, StringComparer.Ordinal))
        {
            bool hasA = a.TryGetValue(k, out var first);
            bool hasB = b.TryGetValue(k, out var second);
            if (hasA && hasB && first.Expected != second.Expected)
                throw new InvalidOperationException("Conflicting baseline. Refresh both plans.");
            var before = hasA ? first.Expected : second.Expected;
            var targetA = hasA ? first.Desired : before;
            var targetB = hasB ? second.Desired : before;
            if (targetA != before || targetB != before)
                output.Add(new(k, before, targetA, targetB));
        }
        return output.ToArray();
    }

    private static Dictionary<Field, Intent> Index(IEnumerable<Intent> input)
    {
        var indexed = new Dictionary<Field, Intent>();
        foreach (var item in input)
        {
            Check(item.Expected);
            Check(item.Desired);
            if (!indexed.TryAdd(item.Field.Canonical(), item))
                throw new InvalidOperationException("Duplicate target.");
        }
        return indexed;
    }

    private static void Check(Value value)
    {
        bool valid = value.State switch
        {
            Reading.Absent => value.Kind == "" && value.Data == "",
            Reading.Present => !string.IsNullOrWhiteSpace(value.Kind) && value.Data is not null,
            _ => false
        };
        if (!valid) throw new InvalidOperationException("Unknown or malformed value.");
    }
}
