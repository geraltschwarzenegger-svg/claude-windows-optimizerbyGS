using System.Globalization;
using Exovance.Core;

namespace Exovance.UI;

/// <summary>
/// Per-controller xHCI Inspector card displaying the full USBView-grade tree
/// (xHCI -> Root Hub -> External Hub -> Port -> Device), descriptor failures,
/// driver info, speed telemetry, and contention alerts.
/// </summary>
public sealed class XhciVisualCardControl : Panel
{
    private DpiTheme _theme;
    private UiLanguage _language = UiLanguage.Ru;
    private readonly XhciControllerSnapshot _controller;
    private readonly ExovanceDarkListView _portList;
    private string _hardwareLine = string.Empty;
    private string _findingsText = string.Empty;
    private Rectangle _findingsRect;

    private string L(string ru, string en) => _language == UiLanguage.Ru ? ru : en;

    public XhciVisualCardControl(DpiTheme theme, XhciControllerSnapshot controller, UiLanguage language = UiLanguage.Ru)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        _controller = controller ?? throw new ArgumentNullException(nameof(controller));
        _language = language;

        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw,
            true);
        BackColor = theme.BgRoot;

        _portList = new ExovanceDarkListView(theme);
        _portList.Columns.Add(L("ПУТЬ ПОРТА", "PORT PATH"), 118);
        _portList.Columns.Add(L("УРОВЕНЬ", "TOPOLOGY"), 96);
        _portList.Columns.Add(L("РОЛЬ", "ROLE"), 102);
        _portList.Columns.Add(L("УСТРОЙСТВО / ДРАЙВЕР", "CONNECTED DEVICE / DRIVER"), 318);
        _portList.Columns.Add("VID:PID", 90);
        _portList.Columns.Add(L("СКОРОСТЬ / СТАТУС", "SPEED / STATUS"), 246);

        Controls.Add(_portList);
        PopulateData();
        UpdateTheme(theme);
    }

    public void SetLanguage(UiLanguage language)
    {
        _language = language;
        _portList.Columns[0].Text = L("ПУТЬ ПОРТА", "PORT PATH");
        _portList.Columns[1].Text = L("УРОВЕНЬ", "TOPOLOGY");
        _portList.Columns[2].Text = L("РОЛЬ", "ROLE");
        _portList.Columns[3].Text = L("УСТРОЙСТВО / ДРАЙВЕР", "CONNECTED DEVICE / DRIVER");
        _portList.Columns[5].Text = L("СКОРОСТЬ / СТАТУС", "SPEED / STATUS");
        PopulateData();
        PerformCardLayout();
        Invalidate();
    }

    private void PopulateData()
    {
        string maskStr = _controller.AffinityMask.HasValue ? $"0x{_controller.AffinityMask.Value:X}" : "Default";
        string livePolling = _controller.DetectedMaxPollingHz is > 0
            ? $"  •  Live Mouse: {_controller.DetectedMaxPollingHz.Value:0} Hz"
            : string.Empty;
        string hubPorts = _controller.RootHub is { } rh
            ? $"  •  Root Hub: {rh.TotalPorts} {L("портов", "ports")} ({rh.ConnectedPortCount} {L("подкл.", "conn.")}" +
              (rh.FailedPortCount > 0 ? $", {rh.FailedPortCount} {L("ошиб.", "err")}" : "") + ")"
            : "";
        string drvInfo = _controller.DriverDetails is { SysFileName: not null } drv
            ? $"  •  {drv.SysFileName} v{drv.PackageVersion ?? _controller.DriverVersion}"
            : $"  •  {_controller.DriverName} v{_controller.DriverVersion}";

        _hardwareLine =
            $"{_controller.Location.FormatBdf()}  •  {_controller.OriginEvidence}{hubPorts}{drvInfo}  •  " +
            $"Policy: {_controller.IrqPolicy}  •  Mask: {maskStr}{livePolling}";

        _portList.Items.Clear();
        if (_controller.RootPortDevices.Count == 0)
        {
            var empty = new ListViewItem(["—", "Root Hub", "—", L("Подключённые USB-устройства не обнаружены", "No USB devices detected"), "—", "—"]);
            empty.ForeColor = _theme.TextSecondary;
            _portList.Items.Add(empty);
        }
        else
        {
            void AddTreeRows(IReadOnlyList<UsbEndpointNode> nodes, int level)
            {
                foreach (var ep in nodes
                             .OrderBy(e => e.PortNumber <= 0 ? int.MaxValue : e.PortNumber)
                             .ThenBy(e => e.DeviceName, StringComparer.OrdinalIgnoreCase))
                {
                    string prefix = level == 0 ? "" : new string(' ', (level - 1) * 2) + "└─ ";
                    string portCol = !string.IsNullOrWhiteSpace(ep.PortPath)
                        ? ep.PortPath
                        : (ep.KnownPortNumber.HasValue ? $"RH.P{ep.KnownPortNumber.Value.ToString(CultureInfo.InvariantCulture)}" : L("Неизв.", "Unknown"));

                    string topoCol = ep.HubDepth == 0
                        ? (ep.IsHub ? L("Хаб (корень)", "Root -> Hub") : L("Корень xHCI", "Direct Root"))
                        : $"Hub +{ep.HubDepth}";

                    string drvSuffix = !string.IsNullOrWhiteSpace(ep.DriverServiceName) ? $" [{ep.DriverServiceName}]" : "";
                    string nameCol = prefix + ep.DeviceName + drvSuffix;

                    string speedLabel = FormatSpeedBadge(ep.NegotiatedSpeed);
                    string speedCol;
                    if (ep.HasDescriptorError)
                    {
                        speedCol = $"[ERR] {ep.ConnectionStatus}" +
                                   (ep.DescriptorErrorCode.HasValue ? $" (code {ep.DescriptorErrorCode.Value})" : "");
                    }
                    else if (ep.IsSpeedDowngraded)
                    {
                        speedCol = $"{speedLabel} [DOWNGRADED < {FormatSpeedBadge(ep.MaxSupportedSpeed)}]";
                    }
                    else if (ep.LivePollingHz is > 0)
                    {
                        speedCol = $"{speedLabel} • {ep.LivePollingHz.Value:0} Hz LIVE";
                    }
                    else if (ep.DescriptorMaxPollingHz is > 0)
                    {
                        speedCol = $"{speedLabel} • {ep.DescriptorMaxPollingHz.Value:0} Hz max";
                    }
                    else
                    {
                        speedCol = speedLabel;
                    }

                    var item = new ListViewItem([
                        portCol,
                        topoCol,
                        ep.Role.ToString(),
                        nameCol,
                        ep.VidPid,
                        speedCol
                    ]);

                    if (ep.HasDescriptorError || ep.IsSpeedDowngraded)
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

                    if (ep.Children.Count > 0)
                    {
                        AddTreeRows(ep.Children, level + 1);
                    }
                }
            }

            AddTreeRows(_controller.RootPortDevices, 0);
        }

        _findingsText = _controller.Findings.Count == 0
            ? L("✓ Чистый путь xHCI — ошибок дескрипторов, конфликтов и снижения скорости не обнаружено.",
                "✓ Clean xHCI path — no descriptor errors, contention, speed downgrades, or Core 0 bottlenecks detected.")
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
            _portList.Columns[0].Width = _theme.Px(118);
            _portList.Columns[1].Width = _theme.Px(96);
            _portList.Columns[2].Width = _theme.Px(102);
            _portList.Columns[3].Width = _theme.Px(318);
            _portList.Columns[4].Width = _theme.Px(90);
            _portList.Columns[5].Width = _theme.Px(246);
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
        int rows = Math.Clamp(Math.Max(1, _portList.Items.Count), 1, 10);
        int listH = _theme.Px(36) + (rows * _theme.Px(32)) + _theme.Px(8);
        _portList.SetBounds(left, listTop, usableW, listH);

        int findingsH = _theme.Px(14) + TextRenderer.MeasureText(_findingsText, _theme.FontSmall,
            new Size(usableW - _theme.Px(20), int.MaxValue), TextFormatFlags.WordBreak | TextFormatFlags.NoPrefix).Height;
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
        DpiTheme.FillAndDrawRounded(g, strip, _theme.Px(2), DpiTheme.DeviceAccent(DeviceCategory.UsbXhci), Color.Transparent, 0f);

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
            _theme.TextSecondary,
            _theme.BgInset,
            _controller.PowerSavingState == PowerSavingSupportState.Enabled ? _theme.StatusWarn : _theme.AccentPrimaryDim);

        PushBadge(
            _controller.MsiEnabled ? "MSI CONFIGURED" : "MSI NOT SET",
            _controller.MsiEnabled ? _theme.StatusOk : _theme.StatusWarn,
            _theme.BgSelected,
            _controller.MsiEnabled ? _theme.AccentPrimaryDim : _theme.StatusWarn);

        PushBadge(_controller.Origin.ToString().ToUpperInvariant(), accent, Color.FromArgb(15, 24, 40), accent);

        var titleRect = new Rectangle(left, _theme.Px(11), Math.Max(_theme.Px(40), bx - left - _theme.Px(8)), _theme.Px(24));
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

        bool hasCrit = _controller.Findings.Any(f => f.Severity == XhciFindingSeverity.Critical);
        bool hasWarn = _controller.Findings.Any(f => f.Severity == XhciFindingSeverity.Warning);
        Color fColor = hasCrit ? _theme.StatusCritical : (hasWarn ? _theme.StatusWarn : _theme.StatusOk);
        Color fBg = hasCrit ? Color.FromArgb(36, 14, 18) : (hasWarn ? Color.FromArgb(34, 25, 12) : _theme.BgSelected);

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
        _ => "Unknown speed"
    };
}
