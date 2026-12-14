using System.Drawing.Drawing2D;

namespace Exovance.UI;

public enum ExovanceColorPalette
{
    RoyalCarbonGold,
    CobaltMoltenAmber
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
    public Color AccentOnPrimaryText { get; }
    public Color AccentSecondary { get; }
    public Color TextPrimary { get; }
    public Color TextSecondary { get; }
    public Color TextMuted { get; }

    public Color StatusOk { get; } = Color.FromArgb(74, 222, 128);       // #4ADE80 Crisp Green
    public Color StatusWarn { get; } = Color.FromArgb(245, 158, 11);     // #F59E0B Molten Amber
    public Color StatusCritical { get; } = Color.FromArgb(244, 63, 94);  // #F43F5E Rose-Crimson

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
    public SolidBrush BrushAccent { get; }

    public Pen PenBorder { get; }
    public Pen PenInset { get; }
    public Pen PenHover { get; }
    public Pen PenFocus { get; }
    public Pen PenSelected { get; }

    private bool _disposed;

    public DpiTheme(int dpi, ExovanceColorPalette palette = ExovanceColorPalette.RoyalCarbonGold)
    {
        Dpi = Math.Clamp(dpi, 96, 384);
        Scale = Dpi / 96.0f;
        Palette = palette;

        bool mint = palette == ExovanceColorPalette.RoyalCarbonGold;
        BgRoot = Color.FromArgb(12, 15, 20);
        BgSurface = Color.FromArgb(17, 21, 28);
        BgInset = Color.FromArgb(16, 20, 27);
        BgCard = Color.FromArgb(23, 28, 36);
        BgCardHover = Color.FromArgb(35, 43, 55);
        BgControl = Color.FromArgb(28, 35, 45);
        BgControlHover = Color.FromArgb(39, 49, 62);
        BgSelected = mint ? Color.FromArgb(24, 53, 51) : Color.FromArgb(30, 48, 76);
        BgSelectedStrong = mint ? Color.FromArgb(22, 72, 64) : Color.FromArgb(34, 64, 106);
        BorderSubtle = Color.FromArgb(49, 58, 72);
        BorderInset = Color.FromArgb(39, 47, 59);
        BorderHover = Color.FromArgb(93, 111, 130);
        AccentPrimary = mint ? Color.FromArgb(88, 226, 190) : Color.FromArgb(127, 185, 255);
        BorderAccent = mint ? Color.FromArgb(128, 242, 211) : Color.FromArgb(160, 205, 255);
        AccentPrimaryDim = mint ? Color.FromArgb(68, 194, 166) : Color.FromArgb(99, 164, 242);
        AccentOnPrimaryText = Color.FromArgb(7, 25, 30);
        AccentSecondary = Color.FromArgb(246, 191, 105);
        TextPrimary = Color.FromArgb(241, 245, 250);
        TextSecondary = Color.FromArgb(185, 197, 212);
        TextMuted = Color.FromArgb(148, 163, 183);
        TierPCore = TextPrimary;
        TierECore = Color.FromArgb(144, 186, 250);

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
        BrushAccent = new SolidBrush(AccentPrimary);

        float w1 = Math.Max(1.0f, Scale);
        PenBorder = new Pen(BorderSubtle, w1);
        PenInset = new Pen(BorderInset, w1);
        PenHover = new Pen(BorderHover, w1);
        PenFocus = new Pen(AccentPrimary, Math.Max(2.0f, 1.8f * Scale));
        PenSelected = new Pen(BorderAccent, Math.Max(1.2f, 1.4f * Scale));
    }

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
        BrushAccent.Dispose();

        PenBorder.Dispose();
        PenInset.Dispose();
        PenHover.Dispose();
        PenFocus.Dispose();
        PenSelected.Dispose();
    }
}
