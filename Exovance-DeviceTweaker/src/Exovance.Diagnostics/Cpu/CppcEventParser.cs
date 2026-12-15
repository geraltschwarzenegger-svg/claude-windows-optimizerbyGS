using System.Globalization;
using System.Xml.Linq;

namespace Exovance.Diagnostics.Cpu;

public sealed record CppcRatingRecord(
    int Group,
    int Number,
    int NominalPerformance,
    int HighestPerformance);

public static class CppcEventParser
{
    public static IReadOnlyDictionary<(int Group, int Number), CppcRatingRecord> ParseEventXmlRecords(
        IEnumerable<string> eventXmlPayloads,
        bool newestFirst = true)
    {
        ArgumentNullException.ThrowIfNull(eventXmlPayloads);
        var map = new Dictionary<(int Group, int Number), (CppcRatingRecord Record, DateTimeOffset? Timestamp)>();

        foreach (var xml in eventXmlPayloads)
        {
            if (string.IsNullOrWhiteSpace(xml))
            {
                continue;
            }

            try
            {
                var doc = XDocument.Parse(xml);
                DateTimeOffset? timestamp = null;
                var timeEl = doc.Descendants()
                    .FirstOrDefault(e => e.Name.LocalName.Equals("TimeCreated", StringComparison.OrdinalIgnoreCase));
                var sysTimeStr = timeEl?.Attribute("SystemTime")?.Value;
                if (!string.IsNullOrWhiteSpace(sysTimeStr) &&
                    DateTimeOffset.TryParse(sysTimeStr, CultureInfo.InvariantCulture, DateTimeStyles.RoundtripKind, out var parsedTs))
                {
                    timestamp = parsedTs;
                }

                var dataElements = doc.Descendants()
                    .Where(e => e.Name.LocalName.Equals("Data", StringComparison.OrdinalIgnoreCase));

                int? group = null;
                int? number = null;
                int? nominal = null;
                int? highest = null;

                foreach (var el in dataElements)
                {
                    var name = el.Attribute("Name")?.Value;
                    if (string.IsNullOrWhiteSpace(name))
                    {
                        continue;
                    }

                    if (!int.TryParse(el.Value.Trim(), NumberStyles.Integer, CultureInfo.InvariantCulture, out int val))
                    {
                        continue;
                    }

                    switch (name)
                    {
                        case "Group":
                            group = val;
                            break;
                        case "Number":
                            number = val;
                            break;
                        case "NominalPerformance":
                            nominal = val;
                            break;
                        case "HighestPerformance":
                            highest = val;
                            break;
                    }
                }

                if (group is >= 0 && number is >= 0 && highest is > 0)
                {
                    var key = (group.Value, number.Value);
                    var record = new CppcRatingRecord(
                        group.Value,
                        number.Value,
                        nominal ?? highest.Value,
                        highest.Value);

                    if (!map.TryGetValue(key, out var existing))
                    {
                        map[key] = (record, timestamp);
                    }
                    else if (timestamp.HasValue && existing.Timestamp.HasValue)
                    {
                        if (timestamp.Value > existing.Timestamp.Value)
                        {
                            map[key] = (record, timestamp);
                        }
                    }
                    else if (!newestFirst)
                    {
                        map[key] = (record, timestamp);
                    }
                }
            }
            catch
            {
                // Ignore malformed event records gracefully.
            }
        }

        return map.ToDictionary(kv => kv.Key, kv => kv.Value.Record);
    }
}
