using System.Drawing.Drawing2D;

namespace Exovance.UI;

// The first five symbols follow the page order.
internal enum Symbol { Devices, Cpu, Usb, Mouse, Network, Search, Gpu, Audio, Storage, Brand, Shield, Pulse }

internal static class Symbols
{
    internal static void Draw(Graphics g, Symbol symbol, Rectangle rect, Color color)
    {
        if (rect.Width <= 0 || rect.Height <= 0) return;
        var state = g.Save();
        try
        {
            g.SmoothingMode = SmoothingMode.AntiAlias;
            g.TranslateTransform(rect.X, rect.Y);
            g.ScaleTransform(rect.Width / 24f, rect.Height / 24f);
            using var pen = new Pen(color, 1.8f) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round };
            using var brush = new SolidBrush(color);
            switch (symbol)
            {
                case Symbol.Brand:
                    g.FillPolygon(brush, [new Point(0, 3), new(6, 3), new(13, 12), new(6, 21), new(0, 21), new(7, 12)]);
                    g.FillPolygon(brush, [new Point(18, 3), new(24, 3), new(16, 13), new(13, 9)]);
                    g.FillPolygon(brush, [new Point(13, 16), new(16, 12), new(24, 21), new(18, 21)]);
                    break;
                case Symbol.Devices:
                    g.DrawRectangle(pen, 2, 4, 20, 14);
                    g.DrawLine(pen, 8, 21, 16, 21);
                    g.DrawLine(pen, 12, 18, 12, 21);
                    break;
                case Symbol.Cpu:
                    g.DrawRectangle(pen, 5, 5, 14, 14);
                    g.DrawRectangle(pen, 9, 9, 6, 6);
                    for (int i = 8; i <= 16; i += 4)
                    {
                        g.DrawLine(pen, 2, i, 5, i);
                        g.DrawLine(pen, 19, i, 22, i);
                        g.DrawLine(pen, i, 2, i, 5);
                        g.DrawLine(pen, i, 19, i, 22);
                    }
                    break;
                case Symbol.Usb:
                    g.DrawLine(pen, 12, 3, 12, 19);
                    g.DrawLines(pen, [new Point(9, 6), new(12, 2), new(15, 6)]);
                    g.DrawLines(pen, [new Point(5, 10), new(5, 13), new(12, 17)]);
                    g.DrawLines(pen, [new Point(19, 8), new(19, 10), new(12, 14)]);
                    g.FillEllipse(brush, 3, 7, 4, 4);
                    g.FillRectangle(brush, 17, 5, 4, 4);
                    g.FillEllipse(brush, 9, 17, 6, 6);
                    break;
                case Symbol.Mouse:
                    using (var shape = DpiTheme.CreateRoundedPath(new Rectangle(5, 2, 14, 20), 7))
                        g.DrawPath(pen, shape);
                    g.DrawLine(pen, 12, 6, 12, 10);
                    break;
                case Symbol.Network:
                    g.DrawRectangle(pen, 9, 2, 6, 6);
                    g.DrawRectangle(pen, 2, 16, 6, 6);
                    g.DrawRectangle(pen, 16, 16, 6, 6);
                    g.DrawLines(pen, [new Point(5, 16), new(5, 12), new(19, 12), new(19, 16)]);
                    g.DrawLine(pen, 12, 8, 12, 12);
                    break;
                case Symbol.Search:
                    g.DrawEllipse(pen, 3, 3, 14, 14);
                    g.DrawLine(pen, 15, 15, 21, 21);
                    break;
                case Symbol.Gpu:
                    g.DrawRectangle(pen, 3, 5, 19, 12);
                    g.DrawEllipse(pen, 12, 8, 6, 6);
                    g.DrawLine(pen, 6, 9, 9, 9);
                    g.DrawLine(pen, 6, 13, 9, 13);
                    g.DrawLine(pen, 7, 20, 15, 20);
                    g.DrawLine(pen, 3, 3, 3, 20);
                    break;
                case Symbol.Audio:
                    for (int i = 0; i < 5; i++)
                    {
                        int h = i switch { 1 => 9, 3 => 7, _ => 3 };
                        g.DrawLine(pen, 4 + 4 * i, 12 - h, 4 + 4 * i, 12 + h);
                    }
                    break;
                case Symbol.Storage:
                    g.DrawRectangle(pen, 3, 4, 18, 16);
                    g.DrawLine(pen, 3, 13, 21, 13);
                    g.FillEllipse(brush, 15, 15, 3, 3);
                    break;
                case Symbol.Shield:
                    g.DrawPolygon(pen, [new Point(12, 2), new(20, 5), new(19, 13), new(12, 21), new(5, 13), new(4, 5)]);
                    g.DrawLine(pen, 9, 12, 11, 14);
                    g.DrawLine(pen, 11, 14, 16, 9);
                    break;
                case Symbol.Pulse:
                    g.DrawLines(pen, [new Point(2, 13), new(7, 13), new(10, 5), new(14, 19), new(17, 13), new(22, 13)]);
                    break;
            }
        }
        finally { g.Restore(state); }
    }
}
