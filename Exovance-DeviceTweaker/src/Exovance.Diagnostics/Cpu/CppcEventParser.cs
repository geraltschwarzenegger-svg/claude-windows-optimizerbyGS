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
        IEnumerable<string> eventXmlPayloads)
    {
        ArgumentNullException.ThrowIfNull(eventXmlPayloads);
        var map = new Dictionary<(int Group, int Number), CppcRatingRecord>();

        foreach (var xml in eventXmlPayloads)
        {
            if (string.IsNullOrWhiteSpace(xml))
            {
                continue;
            }

            try
            {
                var doc = XDocument.Parse(xml);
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
                    map[key] = new CppcRatingRecord(
                        group.Value,
                        number.Value,
                        nominal ?? highest.Value,
                        highest.Value);
                }
            }
            catch
            {
                // Ignore malformed event records gracefully.
            }
        }

        return map;
    }
}
