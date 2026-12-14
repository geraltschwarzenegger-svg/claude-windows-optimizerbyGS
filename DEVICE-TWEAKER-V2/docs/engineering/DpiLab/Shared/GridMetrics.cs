using System.Drawing;

namespace Exovance.DpiLab;

// Input width and measured text are device pixels. Only constants use 96-DPI units.
// Tokens here are synthetic CPU indices, never hardware or registry addresses.
internal readonly record struct GridMetrics(
    int Count, int Columns, int CellWidth, int CellHeight, int Gap)
{
    internal int Rows => (Count + Columns - 1) / Columns;
    internal int Width => Columns * CellWidth + (Columns - 1) * Gap;
    internal int Height => Rows * CellHeight + (Rows - 1) * Gap;

    internal static int Px(int units, int dpi) =>
        checked((int)Math.Round(units * (double)dpi / 96, MidpointRounding.AwayFromZero));

    internal static GridMetrics Create(int count, int width, int dpi, Size label)
    {
        if (count is < 1 or > 128) throw new ArgumentOutOfRangeException(nameof(count));
        if (dpi is < 48 or > 960) throw new ArgumentOutOfRangeException(nameof(dpi));
        var gap = Px(8, dpi);
        var minWidth = Math.Max(Px(112, dpi), label.Width + Px(32, dpi));
        var height = Math.Max(Px(40, dpi), label.Height + Px(16, dpi));
        var columns = Math.Clamp((Math.Max(0, width) + gap) / (minWidth + gap), 1, Math.Min(count, 8));
        // A very narrow host must scroll rather than hide part of a label.
        return new(count, columns, Math.Max(minWidth, (width + gap) / columns - gap), height, gap);
    }

    internal Rectangle Cell(int index)
    {
        if ((uint)index >= (uint)Count) throw new ArgumentOutOfRangeException(nameof(index));
        return new(index % Columns * (CellWidth + Gap), index / Columns * (CellHeight + Gap),
            CellWidth, CellHeight);
    }

    internal int Hit(Point p)
    {
        if (p.X < 0 || p.Y < 0 || p.X >= Width || p.Y >= Height) return -1;
        var index = p.Y / (CellHeight + Gap) * Columns + p.X / (CellWidth + Gap);
        return index < Count && Cell(index).Contains(p) ? index : -1;
    }
}
