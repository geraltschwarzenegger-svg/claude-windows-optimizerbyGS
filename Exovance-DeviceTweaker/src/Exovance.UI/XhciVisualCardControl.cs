using System.Globalization;
using Exovance.Core;

namespace Exovance.UI;

/// <summary>
/// Luxury custom-painted per-controller xHCI Inspector card with ExovanceDarkListView (zero white headers/scrollbars),
/// speed-tier port grouping, pill badges, and rounded diagnostic alert banners.
/// </summary>
public sealed class XhciVisualCardControl : Panel
{
    private DpiTheme _theme;
    private readonly XhciControllerSnapshot _controller;
    private readonly ExovanceDarkListView _portList;
    private string _hardwareLine = string.Empty;
    private string _findingsText = string.Empty;
    private Rectangle _findingsRect;

    public XhciVisualCardControl(DpiTheme theme, XhciControllerSnapshot controller)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        _controller = controller ?? throw new ArgumentNullException(nameof(controller));

        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw,
            true);
        BackColor = theme.BgRoot;

        _portList = new ExovanceDarkListView(theme);
        _portList.Columns.Add("PORT", 64);
        _portList.Columns.Add("TOPOLOGY", 96);
        _portList.Columns.Add("ROLE", 115);
        _portList.Columns.Add("CONNECTED ENDPOINT", 300);
        _portList.Columns.Add("VID:PID", 92);
        _portList.Columns.Add("NEGOTIATED SPEED / TELEMETRY", 245);

        Controls.Add(_portList);
        PopulateData();
        UpdateTheme(theme);
    }

    private void PopulateData()
    {
        string maskStr = _controller.AffinityMask.HasValue ? $"0x{_controller.AffinityMask.Value:X}" : "Default";
        string livePolling = _controller.DetectedMaxPollingHz is > 0
            ? $"  •  Live Mouse: {_controller.DetectedMaxPollingHz.Value:0} Hz"
            : string.Empty;

        _hardwareLine =
            $"{_controller.Location.FormatBdf()}  •  {_controller.OriginEvidence}  •  " +
            $"Policy: {_controller.IrqPolicy}  •  Mask: {maskStr}{livePolling}";

        _portList.Items.Clear();
        if (_controller.RootPortDevices.Count == 0)
        {
            var empty = new ListViewItem(["—", "Root Hub", "Idle", "Free controller — zero USB traffic / ready for dedicated gaming mouse", "—", "Available"]);
            empty.ForeColor = _theme.StatusOk;
            _portList.Items.Add(empty);
        }
        else
        {
            foreach (var ep in _controller.RootPortDevices
                         .OrderByDescending(e => e.NegotiatedSpeed)
                         .ThenBy(e => e.PortNumber))
            {
                string speedLabel = FormatSpeedBadge(ep.NegotiatedSpeed);
                string speedCol = ep.IsSpeedDowngraded
                    ? $"{speedLabel} [DOWNGRADED < {FormatSpeedBadge(ep.MaxSupportedSpeed)}]"
                    : ep.LivePollingHz is > 0
                        ? $"{speedLabel} • {ep.LivePollingHz.Value:0} Hz LIVE"
                        : speedLabel;

                var item = new ListViewItem([
                    $"#{ep.PortNumber.ToString(CultureInfo.InvariantCulture)}",
                    ep.HubDepth == 0 ? "Direct Root" : $"Hub Depth +{ep.HubDepth}",
                    ep.Role.ToString(),
                    ep.DeviceName,
                    ep.VidPid,
                    speedCol
                ]);

                if (ep.IsSpeedDowngraded)
                {
                    item.ForeColor = _theme.StatusCritical;
                }
                else if (ep.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle)
                {
                    item.ForeColor = _theme.AccentPrimary;
                }
                else if (ep.HubDepth >= 1)
                {
                    item.ForeColor = _theme.StatusWarn;
                }

                _portList.Items.Add(item);
            }
        }

        _findingsText = _controller.Findings.Count == 0
            ? "✓ Clean xHCI path — no contention, speed downgrades, or Core 0 bottlenecks detected."
            : string.Join(Environment.NewLine, _controller.Findings.Select(f =>
                $"⚠ [{f.Severity}] {f.Title}  →  {f.Recommendation}"));
    }

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        SuspendLayout();
        try
        {
            BackColor = _theme.BgRoot;
            _portList.UpdateTheme(_theme);
            _portList.Columns[0].Width = _theme.Px(64);
            _portList.Columns[1].Width = _theme.Px(104);
            _portList.Columns[2].Width = _theme.Px(115);
            _portList.Columns[3].Width = _theme.Px(310);
            _portList.Columns[4].Width = _theme.Px(92);
            _portList.Columns[5].Width = _theme.Px(255);
            PerformCardLayout();
            Invalidate();
        }
        finally
        {
            ResumeLayout(performLayout: true);
        }
    }

    protected override void OnResize(EventArgs eventargs)
    {
        base.OnResize(eventargs);
        if (_theme is not null)
        {
            PerformCardLayout();
        }
    }

    private void PerformCardLayout()
    {
        int pad = _theme.Px(18);
        int left = pad + _theme.Px(4);
        int usableW = Math.Max(_theme.Px(540), ClientSize.Width - left - pad);

        int listTop = _theme.Px(64);
        int rows = Math.Clamp(Math.Max(1, _portList.Items.Count), 1, 8);
        int listH = _theme.Px(28) + (rows * _theme.Px(25)) + _theme.Px(8);
        _portList.SetBounds(left, listTop, usableW, listH);

        int lineCount = Math.Max(1, _controller.Findings.Count);
        int findingsH = _theme.Px(14) + (lineCount * _theme.Px(19));
        _findingsRect = new Rectangle(left, _portList.Bottom + _theme.Px(10), usableW, findingsH);

        int totalH = _findingsRect.Bottom + _theme.Px(14);
        if (Height != totalH)
        {
            Height = totalH;
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgRoot);

        var cardRect = new Rectangle(1, 1, Width - 3, Height - 3);
        Color accent = GetOriginColor();
        DpiTheme.FillAndDrawRounded(g, cardRect, _theme.Px(12), _theme.BgCard, _theme.BorderSubtle, Math.Max(1f, _theme.Scale));

        var strip = new Rectangle(_theme.Px(6), _theme.Px(12), _theme.Px(4), Height - _theme.Px(24));
        DpiTheme.FillAndDrawRounded(g, strip, _theme.Px(2), accent, Color.Transparent, 0f);

        int left = _theme.Px(22);
        int bx = Width - _theme.Px(18);
        int by = _theme.Px(12);

        void PushBadge(string txt, Color fg, Color bg, Color brd)
        {
            int w = TextRenderer.MeasureText(txt, _theme.FontBadge).Width + _theme.Px(14);
            bx -= w;
            _theme.DrawPillBadge(g, txt, bx, by, fg, bg, brd);
            bx -= _theme.Px(6);
        }

        PushBadge(
            $"POWER: {_controller.PowerSavingState.ToString().ToUpperInvariant()}",
            _controller.PowerSavingState == PowerSavingSupportState.Enabled ? _theme.StatusWarn : _theme.StatusOk,
            Color.FromArgb(15, 28, 34),
            _controller.PowerSavingState == PowerSavingSupportState.Enabled ? _theme.StatusWarn : _theme.AccentPrimaryDim);

        PushBadge(
            _controller.MsiEnabled ? "MSI ENABLED" : "INTx LEGACY",
            _controller.MsiEnabled ? _theme.StatusOk : _theme.StatusWarn,
            Color.FromArgb(14, 34, 32),
            _controller.MsiEnabled ? _theme.AccentPrimaryDim : _theme.StatusWarn);

        PushBadge(_controller.Origin.ToString().ToUpperInvariant(), accent, Color.FromArgb(15, 24, 40), accent);

        var titleRect = new Rectangle(left, _theme.Px(11), Math.Max(_theme.Px(200), bx - left - _theme.Px(8)), _theme.Px(24));
        TextRenderer.DrawText(
            g,
            $"{_controller.FriendlyName}  ({_controller.VendorId:X4}:{_controller.ProductId:X4})",
            _theme.FontTitle,
            titleRect,
            _theme.TextPrimary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);

        var hwRect = new Rectangle(left, _theme.Px(37), Width - left - _theme.Px(18), _theme.Px(20));
        TextRenderer.DrawText(
            g,
            _hardwareLine,
            _theme.FontMono,
            hwRect,
            _theme.TextSecondary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);

        // Findings rounded inset banner
        bool hasCrit = _controller.Findings.Any(f => f.Severity == XhciFindingSeverity.Critical);
        bool hasWarn = _controller.Findings.Any(f => f.Severity == XhciFindingSeverity.Warning);
        Color fColor = hasCrit ? _theme.StatusCritical : (hasWarn ? _theme.StatusWarn : _theme.StatusOk);
        Color fBg = hasCrit ? Color.FromArgb(36, 14, 18) : (hasWarn ? Color.FromArgb(34, 25, 12) : Color.FromArgb(12, 30, 26));

        DpiTheme.FillAndDrawRounded(g, _findingsRect, _theme.Px(8), fBg, fColor, 1f);
        var fTextRect = Rectangle.Inflate(_findingsRect, -_theme.Px(10), -_theme.Px(5));
        TextRenderer.DrawText(
            g,
            _findingsText,
            _theme.FontSmall,
            fTextRect,
            fColor,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.WordBreak | TextFormatFlags.NoPrefix);
    }

    private Color GetOriginColor() => _controller.Origin switch
    {
        XhciControllerOrigin.CpuDirect => _theme.AccentPrimary,
        XhciControllerOrigin.ChipsetPch => _theme.AccentSecondary,
        XhciControllerOrigin.ThunderboltUsb4 => _theme.StatusWarn,
        XhciControllerOrigin.DiscreteAddIn => _theme.TierECore,
        _ => _theme.TextSecondary
    };

    private static string FormatSpeedBadge(UsbNegotiatedSpeed speed) => speed switch
    {
        UsbNegotiatedSpeed.SuperSpeedPlus20Gbps => "USB 3.2 Gen 2x2 (20 Gbps)",
        UsbNegotiatedSpeed.SuperSpeedPlus10Gbps => "USB 3.2 Gen 2 (10 Gbps)",
        UsbNegotiatedSpeed.SuperSpeed5Gbps => "USB 3.2 Gen 1 (5 Gbps)",
        UsbNegotiatedSpeed.HighSpeed480Mbps => "USB 2.0 High-Speed (480 Mbps)",
        UsbNegotiatedSpeed.FullSpeed12Mbps => "USB 1.1 Full-Speed (12 Mbps)",
        UsbNegotiatedSpeed.LowSpeed => "USB 1.0 Low-Speed (1.5 Mbps)",
        _ => "Negotiated USB"
    };
}
