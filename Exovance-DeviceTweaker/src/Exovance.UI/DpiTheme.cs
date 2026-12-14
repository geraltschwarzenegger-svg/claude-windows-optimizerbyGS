using System.Drawing.Drawing2D;

namespace Exovance.UI;

public enum ExovanceColorPalette
{
    RoyalCarbonGold,
    CobaltMoltenAmber
}

/// <summary>
/// Central DeviceDpi-keyed Luxury Studio GDI/GDI+ theme &amp; vector drawing helper.
/// Supports two distinct boutique hardware color systems (Royal Carbon + Champagne Gold &amp; Cobalt + Molten Amber)
/// with crisp PerMonitorV2 scaling from 100% to 300% DPI and zero per-paint leaks.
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

        if (palette == ExovanceColorPalette.RoyalCarbonGold)
        {
            // Boutique Custom Hardware Aesthetic: Deep Carbon Onyx + Royal Electric Violet + Champagne Gold
            BgRoot = Color.FromArgb(10, 10, 16);            // #0A0A10 Deep Carbon Onyx
            BgSurface = Color.FromArgb(17, 17, 27);         // #11111B Studio Header
            BgInset = Color.FromArgb(13, 13, 21);           // #0D0D15 Recessed Wells
            BgCard = Color.FromArgb(22, 22, 35);            // #161623 Velvet Graphite Card
            BgCardHover = Color.FromArgb(30, 30, 48);       // #1E1E30 Hover
            BgControl = Color.FromArgb(16, 16, 26);         // #10101A Input Fill
            BgControlHover = Color.FromArgb(25, 25, 40);    // #191928 Input Hover
            BgSelected = Color.FromArgb(36, 24, 72);        // #241848 Royal Amethyst Tint
            BgSelectedStrong = Color.FromArgb(52, 34, 104); // #342268 Active Core Fill

            BorderSubtle = Color.FromArgb(41, 41, 62);      // #29293E Hairline Border
            BorderInset = Color.FromArgb(30, 30, 46);       // #1E1E2E Well Border
            BorderHover = Color.FromArgb(88, 68, 152);      // #584498 Amethyst Hover
            BorderAccent = Color.FromArgb(147, 102, 249);   // #9366F9 Royal Electric Violet

            AccentPrimary = Color.FromArgb(139, 92, 246);   // #8B5CF6 Royal Violet
            AccentPrimaryDim = Color.FromArgb(109, 40, 217);
            AccentOnPrimaryText = Color.FromArgb(250, 250, 255);
            AccentSecondary = Color.FromArgb(245, 196, 81); // #F5C451 Champagne Gold

            TextPrimary = Color.FromArgb(245, 245, 250);    // #F5F5FA Crisp Ivory-White
            TextSecondary = Color.FromArgb(162, 166, 189);  // #A2A6BD Cool Silver
            TextMuted = Color.FromArgb(104, 108, 133);      // #686C85 Dim Slate

            TierPCore = Color.FromArgb(245, 196, 81);       // Champagne Gold P-Cores
            TierECore = Color.FromArgb(96, 165, 250);       // Sapphire Blue E-Cores
        }
        else
        {
            // Precision Motorsport Telemetry: Pure Obsidian + Electric Cobalt + Molten Amber
            BgRoot = Color.FromArgb(8, 10, 15);
            BgSurface = Color.FromArgb(15, 19, 28);
            BgInset = Color.FromArgb(11, 14, 21);
            BgCard = Color.FromArgb(19, 24, 35);
            BgCardHover = Color.FromArgb(27, 34, 49);
            BgControl = Color.FromArgb(14, 18, 27);
            BgControlHover = Color.FromArgb(23, 30, 44);
            BgSelected = Color.FromArgb(20, 40, 78);
            BgSelectedStrong = Color.FromArgb(28, 56, 110);

            BorderSubtle = Color.FromArgb(37, 45, 64);
            BorderInset = Color.FromArgb(26, 33, 48);
            BorderHover = Color.FromArgb(59, 98, 168);
            BorderAccent = Color.FromArgb(59, 130, 246);

            AccentPrimary = Color.FromArgb(59, 130, 246);   // #3B82F6 Electric Cobalt
            AccentPrimaryDim = Color.FromArgb(37, 99, 235);
            AccentOnPrimaryText = Color.FromArgb(250, 252, 255);
            AccentSecondary = Color.FromArgb(245, 158, 11); // #F59E0B Molten Amber

            TextPrimary = Color.FromArgb(242, 246, 252);
            TextSecondary = Color.FromArgb(152, 166, 188);
            TextMuted = Color.FromArgb(96, 110, 134);

            TierPCore = Color.FromArgb(96, 165, 250);
            TierECore = Color.FromArgb(167, 139, 250);
        }

        FontHero = CreateScaledFont("Segoe UI", 14.5f, FontStyle.Bold);
        FontTitle = CreateScaledFont("Segoe UI Semibold", 11.5f, FontStyle.Bold);
        FontSubtitle = CreateScaledFont("Segoe UI", 9.0f, FontStyle.Regular);
        FontBody = CreateScaledFont("Segoe UI", 9.25f, FontStyle.Regular);
        FontBodyBold = CreateScaledFont("Segoe UI Semibold", 9.25f, FontStyle.Bold);
        FontMono = CreateScaledFont("Consolas", 9.0f, FontStyle.Regular);
        FontMonoBold = CreateScaledFont("Consolas", 9.0f, FontStyle.Bold);
        FontSmall = CreateScaledFont("Segoe UI", 8.35f, FontStyle.Regular);
        FontBadge = CreateScaledFont("Segoe UI Semibold", 8.0f, FontStyle.Bold);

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
