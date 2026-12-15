using Exovance.Core;
using System.Drawing.Drawing2D;

namespace Exovance.UI;

public enum ExovanceColorPalette
{
    MidnightViolet,
    MidnightBlue
}

/// <summary>
/// Shared device-pixel metrics and resources for one monitor and palette.
/// </summary>
public sealed class DpiTheme : IDisposable
{
    public int Dpi { get; }
    public float Scale { get; }
    public ExovanceColorPalette Palette { get; }

    public Color BgRoot { get; }
    public Color BgSurface { get; }
    public Color BgInset { get; }
    public Color BgCard { get; }
    public Color BgCardHover { get; }
    public Color BgControl { get; }
    public Color BgControlHover { get; }
    public Color BgSelected { get; }
    public Color BgSelectedStrong { get; }

    public Color BorderSubtle { get; }
    public Color BorderInset { get; }
    public Color BorderHover { get; }
    public Color BorderAccent { get; }

    public Color AccentPrimary { get; }
    public Color AccentPrimaryDim { get; }
    public Color AccentFill { get; }
    public Color AccentFillHover { get; }
    public Color AccentOnPrimaryText { get; }
    public Color AccentSecondary { get; }
    public Color TextPrimary { get; }
    public Color TextSecondary { get; }
    public Color TextMuted { get; }

    public Color StatusOk { get; } = Color.FromArgb(196, 181, 253);      // #C4B5FD Soft Lavender
    public Color StatusWarn { get; } = Color.FromArgb(245, 158, 11);     // #F59E0B Molten Amber
    public Color StatusCritical { get; } = Color.FromArgb(251, 70, 104); // #FB4668 Crimson Rose
    public Color ReservedCpu { get; } = Color.FromArgb(196, 181, 253);   // #C4B5FD Reserved CPU
    public Color BgReserved { get; } = Color.FromArgb(38, 28, 66);

    public Color TierPCore { get; }
    public Color TierECore { get; }
    public Color TierLpECore { get; } = Color.FromArgb(244, 114, 182);   // #F472B6 Rose Quartz

    public Font FontHero { get; }
    public Font FontTitle { get; }
    public Font FontSubtitle { get; }
    public Font FontBody { get; }
    public Font FontBodyBold { get; }
    public Font FontMono { get; }
    public Font FontMonoBold { get; }
    public Font FontSmall { get; }
    public Font FontBadge { get; }

    public SolidBrush BrushBgRoot { get; }
    public SolidBrush BrushBgSurface { get; }
    public SolidBrush BrushBgInset { get; }
    public SolidBrush BrushBgCard { get; }
    public SolidBrush BrushBgCell { get; }
    public SolidBrush BrushBgCellSelected { get; }
    public SolidBrush BrushBgCellHover { get; }
    public SolidBrush BrushBgReserved { get; }
    public SolidBrush BrushAccent { get; }

    public Pen PenBorder { get; }
    public Pen PenInset { get; }
    public Pen PenHover { get; }
    public Pen PenFocus { get; }
    public Pen PenSelected { get; }
    public Pen PenWarn { get; }
    public Pen PenCritical { get; }
    public Pen PenReserved { get; }

    private bool _disposed;

    public DpiTheme(int dpi, ExovanceColorPalette palette = ExovanceColorPalette.MidnightViolet)
    {
        Dpi = Math.Clamp(dpi, 96, 384);
        Scale = Dpi / 96.0f;
        Palette = palette;

        bool violet = palette == ExovanceColorPalette.MidnightViolet;
        BgRoot = Color.FromArgb(11, 11, 20);        // #0B0B14
        BgSurface = Color.FromArgb(16, 16, 28);
        BgInset = Color.FromArgb(13, 13, 23);
        BgCard = Color.FromArgb(21, 21, 35);        // #151523
        BgCardHover = Color.FromArgb(35, 34, 53);
        BgControl = Color.FromArgb(18, 18, 31);
        BgControlHover = Color.FromArgb(39, 37, 60);
        BgSelected = violet ? Color.FromArgb(40, 28, 72) : Color.FromArgb(28, 42, 78);
        BgSelectedStrong = violet ? Color.FromArgb(53, 34, 101) : Color.FromArgb(34, 56, 106);
        BorderSubtle = Color.FromArgb(50, 50, 74);
        BorderInset = Color.FromArgb(39, 39, 59);
        BorderHover = Color.FromArgb(109, 105, 145);
        AccentPrimary = violet ? Color.FromArgb(196, 181, 253) : Color.FromArgb(146, 192, 255);
        BorderAccent = violet ? Color.FromArgb(139, 92, 246) : Color.FromArgb(96, 165, 250);    // #8B5CF6
        AccentFill = violet ? Color.FromArgb(116, 65, 217) : Color.FromArgb(48, 89, 190);
        AccentFillHover = violet ? Color.FromArgb(124, 76, 222) : Color.FromArgb(52, 99, 202);
        AccentPrimaryDim = violet ? Color.FromArgb(94, 51, 184) : Color.FromArgb(38, 72, 157);
        AccentOnPrimaryText = Color.White;
        AccentSecondary = Color.FromArgb(251, 191, 36); // #FBBF24
        TextPrimary = Color.FromArgb(246, 245, 255);
        TextSecondary = Color.FromArgb(198, 197, 221);
        TextMuted = Color.FromArgb(159, 159, 187);
        TierPCore = TextPrimary;
        TierECore = Color.FromArgb(96, 165, 250);       // #60A5FA

        FontHero = CreateScaledFont("Segoe UI", 15f, FontStyle.Bold);
        FontTitle = CreateScaledFont("Segoe UI Semibold", 12.75f, FontStyle.Regular);
        FontSubtitle = CreateScaledFont("Segoe UI", 10.5f, FontStyle.Regular);
        FontBody = CreateScaledFont("Segoe UI", 10.5f, FontStyle.Regular);
        FontBodyBold = CreateScaledFont("Segoe UI Semibold", 10.5f, FontStyle.Regular);
        FontMono = CreateScaledFont("Consolas", 9.75f, FontStyle.Regular);
        FontMonoBold = CreateScaledFont("Consolas", 9.75f, FontStyle.Bold);
        FontSmall = CreateScaledFont("Segoe UI", 9.5f, FontStyle.Regular);
        FontBadge = CreateScaledFont("Segoe UI Semibold", 9f, FontStyle.Regular);

        BrushBgRoot = new SolidBrush(BgRoot);
        BrushBgSurface = new SolidBrush(BgSurface);
        BrushBgInset = new SolidBrush(BgInset);
        BrushBgCard = new SolidBrush(BgCard);
        BrushBgCell = new SolidBrush(BgControl);
        BrushBgCellSelected = new SolidBrush(BgSelected);
        BrushBgCellHover = new SolidBrush(BgCardHover);
        BrushBgReserved = new SolidBrush(BgReserved);
        BrushAccent = new SolidBrush(AccentPrimary);

        float w1 = Math.Max(1.0f, Scale);
        PenBorder = new Pen(BorderSubtle, w1);
        PenInset = new Pen(BorderInset, w1);
        PenHover = new Pen(BorderHover, w1);
        PenFocus = new Pen(AccentPrimary, Math.Max(2.0f, 1.8f * Scale));
        PenSelected = new Pen(BorderAccent, Math.Max(1.2f, 1.4f * Scale));
        PenWarn = new Pen(StatusWarn, Math.Max(1.5f, 1.5f * Scale));
        PenCritical = new Pen(StatusCritical, Math.Max(2.0f, 2.0f * Scale));
        PenReserved = new Pen(ReservedCpu, Math.Max(1.5f, 1.5f * Scale));
    }

    public static Color DeviceAccent(DeviceCategory category) => category switch
    {
        DeviceCategory.Gpu => Color.FromArgb(96, 165, 250),      // #60A5FA
        DeviceCategory.UsbXhci => Color.FromArgb(251, 191, 36),  // #FBBF24
        DeviceCategory.Network => Color.FromArgb(56, 189, 248),  // #38BDF8
        DeviceCategory.Audio => Color.FromArgb(244, 114, 182),   // #F472B6
        DeviceCategory.Storage => Color.FromArgb(251, 146, 60),  // #FB923C
        _ => Color.FromArgb(195, 190, 219)
    };

    public int Px(int logicalPixels96) => (int)Math.Round(logicalPixels96 * Scale);

    internal int MarginX(int width) => Math.Max(Px(20), (width - Px(1220)) / 2);

    public static GraphicsPath CreateRoundedPath(Rectangle rect, int radius)
    {
        var path = new GraphicsPath();
        if (rect.Width <= 0 || rect.Height <= 0)
        {
            return path;
        }

        int d = Math.Min(radius * 2, Math.Min(rect.Width, rect.Height));
        if (d <= 2)
        {
            path.AddRectangle(rect);
            return path;
        }

        path.AddArc(rect.X, rect.Y, d, d, 180, 90);
        path.AddArc(rect.Right - d, rect.Y, d, d, 270, 90);
        path.AddArc(rect.Right - d, rect.Bottom - d, d, d, 0, 90);
        path.AddArc(rect.X, rect.Bottom - d, d, d, 90, 90);
        path.CloseFigure();
        return path;
    }

    public static void FillAndDrawRounded(Graphics g, Rectangle rect, int radius, Color fill, Color border, float borderWidth = 1f)
    {
        if (rect.Width <= 1 || rect.Height <= 1) return;
        var prev = g.SmoothingMode;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        try
        {
            using var path = CreateRoundedPath(rect, radius);
            using var brush = new SolidBrush(fill);
            g.FillPath(brush, path);
            if (border.A > 0 && borderWidth > 0f)
            {
                using var pen = new Pen(border, borderWidth);
                g.DrawPath(pen, path);
            }
        }
        finally
        {
            g.SmoothingMode = prev;
        }
    }

    public int DrawPillBadge(Graphics g, string text, int x, int y, Color fg, Color bgFill, Color borderColor)
    {
        var sz = TextRenderer.MeasureText(text, FontBadge);
        int h = Px(20);
        int w = sz.Width + Px(14);
        var rect = new Rectangle(x, y, w, h);
        FillAndDrawRounded(g, rect, Px(10), bgFill, borderColor, Math.Max(1f, Scale));
        TextRenderer.DrawText(
            g, text, FontBadge, rect, fg,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
        return w;
    }

    private Font CreateScaledFont(string family, float ptSize, FontStyle style)
    {
        float pixelHeight = ptSize * (Dpi / 72.0f);
        return new Font(family, pixelHeight, style, GraphicsUnit.Pixel);
    }

    public void Dispose()
    {
        if (_disposed) return;
        _disposed = true;

        FontHero.Dispose();
        FontTitle.Dispose();
        FontSubtitle.Dispose();
        FontBody.Dispose();
        FontBodyBold.Dispose();
        FontMono.Dispose();
        FontMonoBold.Dispose();
        FontSmall.Dispose();
        FontBadge.Dispose();

        BrushBgRoot.Dispose();
        BrushBgSurface.Dispose();
        BrushBgInset.Dispose();
        BrushBgCard.Dispose();
        BrushBgCell.Dispose();
        BrushBgCellSelected.Dispose();
        BrushBgCellHover.Dispose();
        BrushBgReserved.Dispose();
        BrushAccent.Dispose();

        PenBorder.Dispose();
        PenInset.Dispose();
        PenHover.Dispose();
        PenFocus.Dispose();
        PenSelected.Dispose();
        PenWarn.Dispose();
        PenCritical.Dispose();
        PenReserved.Dispose();
    }
}
