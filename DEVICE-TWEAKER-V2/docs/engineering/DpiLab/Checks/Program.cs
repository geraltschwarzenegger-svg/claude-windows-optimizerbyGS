using System.Drawing;
using Exovance.DpiLab;

static void Require(bool ok, string detail)
{
    if (!ok) throw new InvalidOperationException(detail);
}

int cases = 0;
foreach (int count in new[] { 1, 2, 8, 12, 16, 24, 32, 63, 64, 65, 96, 128 })
foreach (int width in new[] { 0, 100, 223, 480, 735, 1024, 1280, 1366, 1920, 2560, 3840 })
foreach (int dpi in new[] { 96, 120, 144, 168, 192, 216, 240, 288 })
{
    string description = $"{count} CPU, {width}px, {dpi} DPI";
    var label = new Size(GridMetrics.Px(85, dpi), GridMetrics.Px(19, dpi));
    var g = GridMetrics.Create(count, width, dpi, label);
    Require(g.Width <= width || (g.Columns == 1 && g.Width == Math.Max(GridMetrics.Px(112, dpi),
        label.Width + GridMetrics.Px(32, dpi))), description);
    Require(g.Hit(new Point(-1, 0)) == -1 && g.Hit(new Point(g.Width, 0)) == -1, description);
    for (int i = 0; i < count; i++)
    {
        var r = g.Cell(i);
        Require(g.Hit(r.Location) == i && g.Hit(new Point(r.Right - 1, r.Bottom - 1)) == i, description);
        Require(g.Hit(new Point(r.Left + r.Width / 2, r.Top + r.Height / 2)) == i, description);
        Require(g.Hit(new Point(r.Right, r.Top)) == -1 && g.Hit(new Point(r.Left, r.Bottom)) == -1, description);
        Require(r.Width >= label.Width && r.Height >= label.Height && r.Right <= g.Width && r.Bottom <= g.Height, description);
    }
    for (int i = count; i < g.Rows * g.Columns; i++)
        Require(g.Hit(new Point(i % g.Columns * (g.CellWidth + g.Gap),
            i / g.Columns * (g.CellHeight + g.Gap))) == -1, description);
    cases++;
}
Console.WriteLine($"PASS: {cases} synthetic layouts. No windows or hardware settings used.");

static void Reject(Action action)
{
    try { action(); }
    catch (InvalidOperationException) { return; }
    throw new Exception("Invalid plan was accepted.");
}

var missing = new Value(Reading.Absent);
var explicitZero = new Value(Reading.Present, "DWORD", "0");
var cpu2 = new Value(Reading.Present, "BINARY", "0400000000000000");
var cpu4 = new Value(Reading.Present, "BINARY", "1000000000000000");
var usb = new Field("synthetic-controller-a", "IRQ", "AssignmentSetOverride");
var auto = new Intent(usb, missing, cpu2, "Auto");
var compact = auto with { Field = usb with { InstanceId = "SYNTHETIC-CONTROLLER-A" }, Reason = "Compact" };
var same = PlanDiff.Compare([auto], [compact]);
Require(same.Length == 1 && same.All(x => x.Auto == x.Compact), "Same operations labelled different");
Require(PlanDiff.Compare([auto with { Desired = missing }], []).Length == 0, "No-op counted as change");
var changed = PlanDiff.Compare([auto], [compact with { Desired = cpu4 }]);
Require(changed.Length == 1 && changed[0].Auto != changed[0].Compact, "Lost CPU change");
var policy = new Intent(new Field("synthetic-controller-a", "IRQ", "DevicePolicy"), missing, explicitZero, "Set policy");
var keep = PlanDiff.Compare([policy], []);
Require(keep.Length == 1 && keep[0].Compact == missing, "Absent setting treated as zero");
var remove = PlanDiff.Compare([], [policy with { Expected = explicitZero, Desired = missing }]);
Require(remove.Length == 1 && remove[0].Auto == explicitZero, "Delete compared as KEEP");
Require(PlanDiff.Compare([auto], [auto with { Field = usb with { InstanceId = "synthetic-controller-b" } }]).Length == 2,
    "Device identity lost");
Reject(() => PlanDiff.Compare([auto, compact], []));
Reject(() => PlanDiff.Compare([auto], [compact with { Expected = cpu4 }]));
Reject(() => PlanDiff.Compare([auto with { Expected = new Value(Reading.Unknown) }], []));
Reject(() => PlanDiff.Compare([], [auto with { Desired = new Value(Reading.Unknown) }]));
Console.WriteLine("PASS: 10 plan comparisons and rejection cases. No settings backend.");
