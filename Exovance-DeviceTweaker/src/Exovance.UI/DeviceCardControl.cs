using System.Globalization;
using Exovance.Core;
using Exovance.Optimization;

namespace Exovance.UI;

/// <summary>
/// Luxury custom-painted Boutique Hardware PCI device card.
/// Features compact vertical 2-column Physical-Core Pod CPU grid on the left,
/// balanced Settings Well on the right, structured per-port USB peripheral mini-cards
/// grouped by speed (3.2 / 2.0 / 1.1) on xHCI cards, and inline RSS tuning on physical NICs.
/// </summary>
public sealed class DeviceCardControl : Panel
{
    private static readonly int?[] MsiLimitOptions = [null, 1, 2, 4, 8, 16, 32];
    private static readonly (string Label, int Value)[] RssProfileOptions =
    [
        ("ClosestProcessorStatic (4) [Hybrid]", 4),
        ("ClosestProcessor (1)", 1),
        ("NUMAScaling (2)", 2),
        ("NUMAScalingStatic (3)", 3),
        ("Balanced (5)", 5)
    ];

    private DpiTheme _theme;
    private readonly PciDeviceSnapshot _device;
    private readonly bool _isReadOnly;
    private readonly bool _hasRssEditor;
    private readonly IReadOnlyList<UsbEndpointNode> _sortedUsbEndpoints;
    private bool _suppressEvents;

    private Rectangle _settingsWellRect;
    private Rectangle _usbDeckRect;
    private readonly List<(UsbEndpointNode Endpoint, Rectangle Bounds)> _usbPortCardRects = new();
    private Rectangle _footerRect;

    private readonly CpuAffinityGridControl _affinityGrid;
    private readonly ExovanceToggle _tglMsi;
    private readonly ExovanceDropdown _cmbMsiLimit;
    private readonly ExovanceDropdown _cmbPolicy;
    private readonly ExovanceDropdown _cmbPriority;
    private readonly ExovanceButton _btnRevert;

    // Inline dark RSS panel (physical Network Adapters only)
    private Panel? _rssPanel;
    private ExovanceDropdown? _cmbRssMode;
    private ExovanceDropdown? _cmbRssProfile;
    private ExovanceDropdown? _cmbRssBase;
    private ExovanceDropdown? _cmbRssMax;
    private ExovanceDropdown? _cmbRssQueues;
    private ExovanceDropdown? _cmbRssMaxProcs;

    public event EventHandler? PendingStateChanged;

    public PciDeviceSnapshot Device => _device;
    public bool IsReadOnly => _isReadOnly;
    public bool HasRssEditor => _hasRssEditor;
    public bool HasPendingChanges { get; private set; }

    public DeviceCardControl(DpiTheme theme, PciDeviceSnapshot device, IReadOnlyList<LogicalCpuInfo> group0Cpus)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        _device = device ?? throw new ArgumentNullException(nameof(device));
        ArgumentNullException.ThrowIfNull(group0Cpus);

        _isReadOnly = device.NetworkDetails?.IsVirtual == true || device.GpuClass == GpuClass.Virtual;
        _hasRssEditor = device.Category == DeviceCategory.Network &&
                        device.NetworkDetails is { IsVirtual: false, ClassRegistryPath: not null };

        _sortedUsbEndpoints = device.XhciDetails is { } xhci
            ? xhci.RootPortDevices
                .OrderByDescending(e => e.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle or UsbDeviceRole.Keyboard)
                .ThenByDescending(e => e.NegotiatedSpeed)
                .ThenBy(e => e.PortNumber)
                .ToList()
            : Array.Empty<UsbEndpointNode>();

        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw,
            true);
        BackColor = theme.BgRoot;

        _affinityGrid = new CpuAffinityGridControl(theme) { Enabled = !_isReadOnly };
        _affinityGrid.BindTopology(group0Cpus, device.AffinityMask ?? 0UL);

        _tglMsi = new ExovanceToggle(theme, device.MsiEnabled)
        {
            Enabled = !_isReadOnly && device.MsiCapability != MsiCapability.None,
            OnText = device.MsiCapability == MsiCapability.MsiX ? "Enabled (MSI-X)" : "Enabled (MSI)",
            OffText = "Disabled (INTx)"
        };
        _tglMsi.CheckedChanged += (_, _) => { if (!_suppressEvents) RecomputePending(); };

        _cmbMsiLimit = new ExovanceDropdown(theme)
        {
            Enabled = !_isReadOnly && device.MsiCapability != MsiCapability.None
        };
        _cmbMsiLimit.SetItems(
            MsiLimitOptions.Select(o => (object)(o.HasValue ? o.Value.ToString(CultureInfo.InvariantCulture) : "Unlimited (Driver Default)")),
            Math.Max(0, Array.IndexOf(MsiLimitOptions, device.MsiLimit)));
        _cmbMsiLimit.SelectedIndexChanged += (_, _) => { if (!_suppressEvents) RecomputePending(); };

        _cmbPolicy = new ExovanceDropdown(theme) { Enabled = !_isReadOnly };
        var policies = Enum.GetValues<IrqPolicy>().Cast<object>().ToList();
        _cmbPolicy.SetItems(policies, Math.Max(0, policies.IndexOf(device.IrqPolicy)));
        _cmbPolicy.SelectedIndexChanged += (_, _) =>
        {
            if (!_suppressEvents)
            {
                Invalidate();
                RecomputePending();
            }
        };

        _cmbPriority = new ExovanceDropdown(theme) { Enabled = !_isReadOnly };
        var prios = Enum.GetValues<IrqPriority>().Cast<object>().ToList();
        _cmbPriority.SetItems(prios, Math.Max(0, prios.IndexOf(device.IrqPriority)));
        _cmbPriority.SelectedIndexChanged += (_, _) => { if (!_suppressEvents) RecomputePending(); };

        _btnRevert = new ExovanceButton(theme, "Revert Changes", ExovanceButtonVariant.Warning)
        {
            Visible = false
        };
        _btnRevert.Click += (_, _) => RevertToBaseline();

        _affinityGrid.MaskChanged += (_, mask) =>
        {
            if (_suppressEvents) return;
            if (mask != 0 && GetSelectedPolicy() != IrqPolicy.SpecifiedProcessors)
            {
                _suppressEvents = true;
                _cmbPolicy.SelectedItem = IrqPolicy.SpecifiedProcessors;
                _suppressEvents = false;
            }
            else if (mask == 0 && GetSelectedPolicy() == IrqPolicy.SpecifiedProcessors)
            {
                _suppressEvents = true;
                _cmbPolicy.SelectedItem = IrqPolicy.MachineDefault;
                _suppressEvents = false;
            }
            Invalidate();
            RecomputePending();
        };

        Controls.AddRange([_affinityGrid, _tglMsi, _cmbMsiLimit, _cmbPolicy, _cmbPriority, _btnRevert]);

        if (_hasRssEditor)
        {
            BuildRssEditorSection(Math.Max(1, group0Cpus.Count));
        }

        UpdateTheme(theme);
    }

    private void BuildRssEditorSection(int group0CpuCount)
    {
        var nic = _device.NetworkDetails!;
        var rss = nic.RegistryRss;
        int maxCpu = Math.Max(0, group0CpuCount - 1);

        _rssPanel = new Panel();
        _rssPanel.Paint += PaintRssPanel;

        _cmbRssMode = new ExovanceDropdown(_theme);
        _cmbRssMode.SetItems(["Keep Current (Safe)", "Custom RSS Bounds", "Disable RSS (*RSS=0)"], 0);

        _cmbRssProfile = new ExovanceDropdown(_theme);
        int profIdx = Array.FindIndex(RssProfileOptions, p => p.Value == (rss.Profile ?? 4));
        _cmbRssProfile.SetItems(RssProfileOptions.Select(p => (object)p.Label), Math.Max(0, profIdx));

        var cpuOptions = Enumerable.Range(0, group0CpuCount).Select(i => (object)$"CPU {i}").ToList();
        int baseDefault = Math.Clamp(rss.BaseProcessor ?? Math.Min(2, maxCpu), 0, maxCpu);
        int maxDefault = Math.Clamp(rss.MaxProcessor ?? Math.Min(Math.Max(2, baseDefault + 2), maxCpu), 0, maxCpu);

        _cmbRssBase = new ExovanceDropdown(_theme);
        _cmbRssBase.SetItems(cpuOptions, baseDefault);

        _cmbRssMax = new ExovanceDropdown(_theme);
        _cmbRssMax.SetItems(cpuOptions, maxDefault);

        var queueOptions = Enumerable.Range(1, Math.Clamp(group0CpuCount, 1, 16)).Select(i => (object)i.ToString(CultureInfo.InvariantCulture)).ToList();
        _cmbRssQueues = new ExovanceDropdown(_theme);
        _cmbRssQueues.SetItems(queueOptions, Math.Clamp((rss.NumQueues ?? 2) - 1, 0, queueOptions.Count - 1));

        _cmbRssMaxProcs = new ExovanceDropdown(_theme);
        _cmbRssMaxProcs.SetItems(queueOptions, Math.Clamp((rss.MaxProcessors ?? 2) - 1, 0, queueOptions.Count - 1));

        void OnRssChanged(object? s, EventArgs e)
        {
            UpdateRssInputEnabledState();
            _rssPanel?.Invalidate();
            if (!_suppressEvents) RecomputePending();
        }

        _cmbRssMode.SelectedIndexChanged += OnRssChanged;
        _cmbRssProfile.SelectedIndexChanged += OnRssChanged;
        _cmbRssBase.SelectedIndexChanged += OnRssChanged;
        _cmbRssMax.SelectedIndexChanged += OnRssChanged;
        _cmbRssQueues.SelectedIndexChanged += OnRssChanged;
        _cmbRssMaxProcs.SelectedIndexChanged += OnRssChanged;

        _rssPanel.Controls.AddRange([_cmbRssMode, _cmbRssProfile, _cmbRssBase, _cmbRssMax, _cmbRssQueues, _cmbRssMaxProcs]);
        Controls.Add(_rssPanel);
        UpdateRssInputEnabledState();
    }

    private void PaintRssPanel(object? sender, PaintEventArgs e)
    {
        if (_rssPanel is null || _device.NetworkDetails is not { } nic) return;
        var g = e.Graphics;
        g.Clear(_theme.BgCard);

        var rect = new Rectangle(0, 0, _rssPanel.Width - 1, _rssPanel.Height - 1);
        DpiTheme.FillAndDrawRounded(g, rect, _theme.Px(9), _theme.BgInset, nic.HasRssDrift ? _theme.StatusWarn : _theme.BorderInset, 1f);

        int p = _theme.Px(12);
        string title = $"RSS Receive-Side Scaling  •  Driver: {nic.DriverFileName} ({nic.DriverModel})";
        TextRenderer.DrawText(g, title, _theme.FontBodyBold, new Point(p, _theme.Px(8)), _theme.AccentSecondary, TextFormatFlags.NoPrefix);

        if (nic.HasRssDrift)
        {
            string drift = "⚠ " + string.Join(" | ", nic.RssDriftDetails);
            var driftRect = new Rectangle(p, _theme.Px(28), Math.Max(40, _rssPanel.Width - (p * 2)), _theme.Px(18));
            TextRenderer.DrawText(g, drift, _theme.FontSmall, driftRect, _theme.StatusWarn, TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
        }

        int lblY = (nic.HasRssDrift ? _theme.Px(52) : _theme.Px(34)) + _theme.Px(5);
        DrawInlineLabel(g, "Action:", _cmbRssMode!, lblY);
        DrawInlineLabel(g, "Profile:", _cmbRssProfile!, lblY);
        DrawInlineLabel(g, "Base:", _cmbRssBase!, lblY);
        DrawInlineLabel(g, "Max:", _cmbRssMax!, lblY);
        DrawInlineLabel(g, "Q:", _cmbRssQueues!, lblY);
        DrawInlineLabel(g, "P:", _cmbRssMaxProcs!, lblY);
    }

    private void DrawInlineLabel(Graphics g, string label, Control target, int y)
    {
        int w = TextRenderer.MeasureText(label, _theme.FontSmall).Width;
        TextRenderer.DrawText(g, label, _theme.FontSmall, new Point(Math.Max(4, target.Left - w - _theme.Px(4)), y), _theme.TextSecondary, TextFormatFlags.NoPrefix);
    }

    private void UpdateRssInputEnabledState()
    {
        if (!_hasRssEditor || _cmbRssMode is null) return;
        bool custom = _cmbRssMode.SelectedIndex == 1;
        _cmbRssProfile!.Enabled = custom;
        _cmbRssBase!.Enabled = custom;
        _cmbRssMax!.Enabled = custom;
        _cmbRssQueues!.Enabled = custom;
        _cmbRssMaxProcs!.Enabled = custom;
    }

    public ManualRssEdit? GetPendingRssEdit()
    {
        if (!_hasRssEditor || _cmbRssMode is null) return null;
        var mode = _cmbRssMode.SelectedIndex switch
        {
            1 => RssEditMode.EnabledCustom,
            2 => RssEditMode.Disabled,
            _ => RssEditMode.KeepCurrent
        };

        if (mode == RssEditMode.KeepCurrent)
        {
            return new ManualRssEdit(RssEditMode.KeepCurrent, null, null, null, null, null);
        }

        int profIdx = Math.Clamp(_cmbRssProfile!.SelectedIndex, 0, RssProfileOptions.Length - 1);
        return new ManualRssEdit(
            mode,
            RssProfileOptions[profIdx].Value,
            Math.Max(0, _cmbRssBase!.SelectedIndex),
            Math.Max(0, _cmbRssMax!.SelectedIndex),
            Math.Max(1, _cmbRssQueues!.SelectedIndex + 1),
            Math.Max(1, _cmbRssMaxProcs!.SelectedIndex + 1));
    }

    public ManualDeviceEdit GetPendingEdit()
    {
        return new ManualDeviceEdit(
            _device,
            _tglMsi.Checked,
            GetSelectedMsiLimit(),
            GetSelectedPolicy(),
            GetSelectedPriority(),
            _affinityGrid.AffinityMask == 0 ? null : _affinityGrid.AffinityMask,
            GetPendingRssEdit());
    }

    public void RevertToBaseline()
    {
        _suppressEvents = true;
        try
        {
            _tglMsi.Checked = _device.MsiEnabled;
            _cmbMsiLimit.SelectedIndex = Math.Max(0, Array.IndexOf(MsiLimitOptions, _device.MsiLimit));
            _cmbPolicy.SelectedItem = _device.IrqPolicy;
            _cmbPriority.SelectedItem = _device.IrqPriority;
            _affinityGrid.AffinityMask = _device.AffinityMask ?? 0UL;
            if (_hasRssEditor && _cmbRssMode is not null)
            {
                _cmbRssMode.SelectedIndex = 0;
                UpdateRssInputEnabledState();
            }
        }
        finally
        {
            _suppressEvents = false;
        }
        Invalidate();
        RecomputePending();
    }

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        SuspendLayout();
        try
        {
            BackColor = _theme.BgRoot;
            _affinityGrid.UpdateTheme(_theme);
            _tglMsi.UpdateTheme(_theme);
            _cmbMsiLimit.UpdateTheme(_theme);
            _cmbPolicy.UpdateTheme(_theme);
            _cmbPriority.UpdateTheme(_theme);
            _btnRevert.UpdateTheme(_theme);

            if (_hasRssEditor && _rssPanel is not null)
            {
                _rssPanel.BackColor = _theme.BgCard;
                _cmbRssMode!.UpdateTheme(_theme);
                _cmbRssProfile!.UpdateTheme(_theme);
                _cmbRssBase!.UpdateTheme(_theme);
                _cmbRssMax!.UpdateTheme(_theme);
                _cmbRssQueues!.UpdateTheme(_theme);
                _cmbRssMaxProcs!.UpdateTheme(_theme);
            }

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
        int innerLeft = pad + _theme.Px(4);
        int usableW = Math.Max(_theme.Px(540), ClientSize.Width - innerLeft - pad);

        int bodyTop = _theme.Px(46);

        // 1. Compact Vertical 2-Column CPU Affinity Grid on the Left (hugs its exact 2-column width!)
        _affinityGrid.Location = new Point(innerLeft, bodyTop);
        _affinityGrid.RecalculateLayout();
        int gridW = _affinityGrid.PreferredCompactWidth;

        // 2. Balanced Settings Well on the Right (fills remaining width cleanly without awkward dead gap)
        int swLeft = innerLeft + gridW + _theme.Px(16);
        int settingsWellW = Math.Max(_theme.Px(300), usableW - gridW - _theme.Px(16));
        int swPad = _theme.Px(16);
        int labelW = _theme.Px(96);
        int ctrlLeft = swLeft + swPad + labelW;
        int ctrlW = Math.Max(_theme.Px(150), settingsWellW - (swPad * 2) - labelW);
        int ctrlH = _theme.Px(29);
        int rowStep = _theme.Px(37);
        int ry = bodyTop + _theme.Px(14);

        _tglMsi.SetBounds(ctrlLeft, ry, ctrlW, ctrlH);
        ry += rowStep;
        _cmbMsiLimit.SetBounds(ctrlLeft, ry, ctrlW, ctrlH);
        ry += rowStep;
        _cmbPolicy.SetBounds(ctrlLeft, ry, ctrlW, ctrlH);
        ry += rowStep;
        _cmbPriority.SetBounds(ctrlLeft, ry, ctrlW, ctrlH);
        ry += rowStep;

        int wellContentH = (ry - bodyTop) + (_btnRevert.Visible ? _theme.Px(36) : _theme.Px(8));
        if (_btnRevert.Visible)
        {
            _btnRevert.SetBounds(ctrlLeft, ry, ctrlW, _theme.Px(29));
        }

        _settingsWellRect = new Rectangle(swLeft, bodyTop, settingsWellW, Math.Max(_affinityGrid.Height, wellContentH));

        int bottomY = Math.Max(_affinityGrid.Bottom, _settingsWellRect.Bottom) + _theme.Px(12);

        // 3. Structured Visual Connected USB Peripherals Deck (for xHCI cards!)
        _usbPortCardRects.Clear();
        _usbDeckRect = Rectangle.Empty;

        if (_device.XhciDetails is { } xhci)
        {
            int deckPad = _theme.Px(10);
            int headerH = _theme.Px(26);

            if (_sortedUsbEndpoints.Count == 0)
            {
                int emptyH = _theme.Px(38);
                _usbDeckRect = new Rectangle(innerLeft, bottomY, usableW, emptyH);
                bottomY = _usbDeckRect.Bottom + _theme.Px(10);
            }
            else
            {
                int cols = usableW >= _theme.Px(620) ? 2 : 1;
                int gap = _theme.Px(8);
                int miniW = (usableW - (deckPad * 2) - ((cols - 1) * gap)) / cols;
                int miniH = _theme.Px(48);
                int rows = (int)Math.Ceiling(_sortedUsbEndpoints.Count / (double)cols);

                int deckH = headerH + deckPad + (rows * miniH) + (Math.Max(0, rows - 1) * gap);
                _usbDeckRect = new Rectangle(innerLeft, bottomY, usableW, deckH);

                for (int i = 0; i < _sortedUsbEndpoints.Count; i++)
                {
                    int col = i % cols;
                    int row = i / cols;
                    int mx = innerLeft + deckPad + (col * (miniW + gap));
                    int my = bottomY + headerH + (row * (miniH + gap));
                    _usbPortCardRects.Add((_sortedUsbEndpoints[i], new Rectangle(mx, my, miniW, miniH)));
                }

                bottomY = _usbDeckRect.Bottom + _theme.Px(10);
            }
        }

        // 4. Inline RSS Bar (for physical Network Adapters)
        if (_hasRssEditor && _rssPanel is not null && _device.NetworkDetails is { } nic)
        {
            int rssTopRow = nic.HasRssDrift ? _theme.Px(52) : _theme.Px(34);
            int ch = _theme.Px(26);
            int rx = _theme.Px(54);

            _cmbRssMode!.SetBounds(rx, rssTopRow, _theme.Px(148), ch);
            rx = _cmbRssMode.Right + _theme.Px(50);
            _cmbRssProfile!.SetBounds(rx, rssTopRow, _theme.Px(185), ch);
            rx = _cmbRssProfile.Right + _theme.Px(42);
            _cmbRssBase!.SetBounds(rx, rssTopRow, _theme.Px(72), ch);
            rx = _cmbRssBase.Right + _theme.Px(38);
            _cmbRssMax!.SetBounds(rx, rssTopRow, _theme.Px(72), ch);
            rx = _cmbRssMax.Right + _theme.Px(26);
            _cmbRssQueues!.SetBounds(rx, rssTopRow, _theme.Px(52), ch);
            rx = _cmbRssQueues.Right + _theme.Px(24);
            _cmbRssMaxProcs!.SetBounds(rx, rssTopRow, _theme.Px(52), ch);

            int rssH = rssTopRow + ch + _theme.Px(12);
            _rssPanel.SetBounds(innerLeft, bottomY, usableW, rssH);
            bottomY = _rssPanel.Bottom + _theme.Px(8);
        }

        _footerRect = new Rectangle(innerLeft, bottomY, usableW, _theme.Px(22));
        int totalH = _footerRect.Bottom + _theme.Px(12);
        if (Height != totalH)
        {
            Height = totalH;
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgRoot);

        // 1. Rounded luxury card surface
        var cardRect = new Rectangle(1, 1, Width - 3, Height - 3);
        Color borderCol = HasPendingChanges ? _theme.AccentSecondary : _theme.BorderSubtle;
        DpiTheme.FillAndDrawRounded(g, cardRect, _theme.Px(12), _theme.BgCard, borderCol, HasPendingChanges ? Math.Max(1.6f, 1.5f * _theme.Scale) : Math.Max(1f, _theme.Scale));

        // Left category vertical accent bar
        var accentStrip = new Rectangle(_theme.Px(7), _theme.Px(14), _theme.Px(4), Height - _theme.Px(28));
        DpiTheme.FillAndDrawRounded(g, accentStrip, _theme.Px(2), GetCategoryAccentColor(), Color.Transparent, 0f);

        int innerLeft = _theme.Px(22);
        int rightEdge = Width - _theme.Px(18);

        // 2. Right-aligned Pill Badges
        int bx = rightEdge;
        int by = _theme.Px(13);

        void PushBadgeRight(string text, Color fg, Color bg, Color border)
        {
            int w = TextRenderer.MeasureText(text, _theme.FontBadge).Width + _theme.Px(14);
            bx -= w;
            _theme.DrawPillBadge(g, text, bx, by, fg, bg, border);
            bx -= _theme.Px(6);
        }

        if (HasPendingChanges)
        {
            PushBadgeRight("MODIFIED", Color.FromArgb(18, 14, 6), _theme.AccentSecondary, _theme.AccentSecondary);
        }

        if (_device.MsiCapability != MsiCapability.None)
        {
            string msiTag = _tglMsi.Checked
                ? (_device.LiveIrqVectors.Count > 0 ? $"MSI ({_device.LiveIrqVectors.Count})" : _device.MsiCapability.ToString().ToUpperInvariant())
                : "INTx";
            PushBadgeRight(msiTag, _tglMsi.Checked ? _theme.StatusOk : _theme.StatusWarn, _theme.BgInset, _tglMsi.Checked ? _theme.StatusOk : _theme.StatusWarn);
        }

        if (_device.XhciDetails is not null)
        {
            bool cpuDirect = _device.XhciDetails.Origin == XhciControllerOrigin.CpuDirect;
            Color origColor = cpuDirect ? _theme.AccentSecondary : _theme.AccentPrimary;
            PushBadgeRight(cpuDirect ? "CPU-DIRECT" : _device.XhciDetails.Origin.ToString().ToUpperInvariant(), origColor, _theme.BgInset, origColor);
            if (_device.XhciDetails.HasHighRateGamingMouse)
            {
                PushBadgeRight("2K–8K HZ", Color.FromArgb(18, 14, 6), _theme.AccentSecondary, _theme.AccentSecondary);
            }
        }
        else if (_device.NetworkDetails is not null)
        {
            string drvTag = _device.NetworkDetails.IsVirtual ? "VIRTUAL READ-ONLY" : _device.NetworkDetails.DriverModel.ToString().ToUpperInvariant();
            Color nc = _device.NetworkDetails.IsVirtual ? _theme.StatusWarn : _theme.AccentPrimary;
            PushBadgeRight(drvTag, nc, _theme.BgInset, nc);
        }
        else if (_device.Category == DeviceCategory.Gpu)
        {
            PushBadgeRight(_device.GpuClass.ToString().ToUpperInvariant(), _theme.TierECore, _theme.BgInset, _theme.TierECore);
        }

        Color catColor = GetCategoryAccentColor();
        PushBadgeRight(FormatCategoryShort(_device.Category), catColor, _theme.BgInset, catColor);

        // 3. Device Title (NoPrefix prevents '&' corruption!)
        var titleRect = new Rectangle(innerLeft, _theme.Px(12), Math.Max(_theme.Px(180), bx - innerLeft - _theme.Px(8)), _theme.Px(24));
        TextRenderer.DrawText(
            g, _device.FriendlyName, _theme.FontTitle, titleRect, _theme.TextPrimary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);

        // 4. Rounded Settings Well on the Right
        DpiTheme.FillAndDrawRounded(g, _settingsWellRect, _theme.Px(10), _theme.BgInset, _theme.BorderInset, Math.Max(1f, _theme.Scale));

        int swLabelX = _settingsWellRect.X + _theme.Px(16);
        DrawSettingLabel(g, "MSI Mode:", swLabelX, _tglMsi);
        DrawSettingLabel(g, "MSI Limit:", swLabelX, _cmbMsiLimit);
        DrawSettingLabel(g, "IRQ Policy:", swLabelX, _cmbPolicy);
        DrawSettingLabel(g, "IRQ Priority:", swLabelX, _cmbPriority);

        // 5. Visual Connected USB Peripherals Deck (Mice, Keyboards, Mics, Audio, Cameras grouped by speed!)
        if (_device.XhciDetails is { } xhciDetails && _usbDeckRect.Width > 0)
        {
            PaintUsbPeripheralsDeck(g, xhciDetails);
        }

        // 6. Crisp Monospace Footer Strip (Mask + BDF + exact PNP Instance ID with intact '&'!)
        ulong curMask = _affinityGrid.AffinityMask;
        string maskHex = curMask > 0 ? $"0x{curMask:X}" : "Default";
        string bdf = _device.Location.Bus >= 0 ? _device.Location.FormatBdf() : "Virtual";
        string footer = $"IRQ Mask: {maskHex}   •   {bdf}   •   PNP: {_device.InstanceId}";
        TextRenderer.DrawText(
            g, footer, _theme.FontMono, _footerRect, _theme.TextSecondary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
    }

    private void PaintUsbPeripheralsDeck(Graphics g, XhciControllerSnapshot xhci)
    {
        if (_sortedUsbEndpoints.Count == 0)
        {
            bool isCpuDirect = xhci.Origin == XhciControllerOrigin.CpuDirect;
            Color bannerColor = isCpuDirect ? _theme.AccentSecondary : _theme.TextSecondary;
            Color bannerBg = isCpuDirect ? Color.FromArgb(30, 24, 14) : _theme.BgInset;
            DpiTheme.FillAndDrawRounded(g, _usbDeckRect, _theme.Px(8), bannerBg, isCpuDirect ? _theme.AccentSecondary : _theme.BorderInset, 1f);

            string msg = isCpuDirect
                ? "★  Свободный CPU-Direct xHCI контроллер — 0 активных устройств (лучший прямой порт процессора для игровой мыши)"
                : "○  Нет подключённых USB-устройств на этом контроллере";
            var textRect = Rectangle.Inflate(_usbDeckRect, -_theme.Px(12), 0);
            TextRenderer.DrawText(g, msg, _theme.FontSmall, textRect, bannerColor,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
            return;
        }

        DpiTheme.FillAndDrawRounded(g, _usbDeckRect, _theme.Px(10), _theme.BgInset, _theme.BorderInset, 1f);

        string deckTitle = $"ПОДКЛЮЧЁННЫЕ USB-УСТРОЙСТВА ({_sortedUsbEndpoints.Count})   •   СОРТИРОВКА ПО РОЛИ И СКОРОСТИ ПОРТА (3.2 / 2.0 / 1.1)";
        var hdrRect = new Rectangle(_usbDeckRect.X + _theme.Px(12), _usbDeckRect.Y + _theme.Px(4), _usbDeckRect.Width - _theme.Px(24), _theme.Px(20));
        TextRenderer.DrawText(g, deckTitle, _theme.FontBadge, hdrRect, _theme.TextSecondary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);

        foreach (var (ep, rect) in _usbPortCardRects)
        {
            Color roleColor = GetUsbRoleColor(ep.Role);
            Color border = ep.IsSpeedDowngraded ? _theme.StatusCritical : _theme.BorderSubtle;
            DpiTheme.FillAndDrawRounded(g, rect, _theme.Px(8), _theme.BgCard, border, 1f);

            // Role color pip on left of mini-card
            var pip = new Rectangle(rect.X + _theme.Px(5), rect.Y + _theme.Px(8), _theme.Px(3), rect.Height - _theme.Px(16));
            DpiTheme.FillAndDrawRounded(g, pip, _theme.Px(2), roleColor, Color.Transparent, 0f);

            int rightX = rect.Right - _theme.Px(8);
            int pillY = rect.Y + _theme.Px(6);

            // Speed / Polling pill on top-right of mini-card (only show Hz for HID input devices!)
            bool isHidInput = ep.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle or UsbDeviceRole.Keyboard or UsbDeviceRole.GameController;
            string speedTag = ep.IsSpeedDowngraded
                ? "DOWNGRADED!"
                : (isHidInput && ep.LivePollingHz is >= 500)
                    ? $"{FormatShortSpeed(ep.NegotiatedSpeed)} • {ep.LivePollingHz.Value:0} Hz"
                    : FormatShortSpeed(ep.NegotiatedSpeed);
            Color speedColor = ep.IsSpeedDowngraded
                ? _theme.StatusCritical
                : (ep.NegotiatedSpeed >= UsbNegotiatedSpeed.SuperSpeed5Gbps ? _theme.AccentSecondary : _theme.TextSecondary);
            int sw = TextRenderer.MeasureText(speedTag, _theme.FontBadge).Width + _theme.Px(12);
            rightX -= sw;
            _theme.DrawPillBadge(g, speedTag, rightX, pillY, speedColor, _theme.BgInset, speedColor);
            rightX -= _theme.Px(5);

            // Role pill next to speed pill
            string roleTag = FormatUsbRoleTag(ep.Role);
            int rw = TextRenderer.MeasureText(roleTag, _theme.FontBadge).Width + _theme.Px(12);
            rightX -= rw;
            _theme.DrawPillBadge(g, roleTag, rightX, pillY, roleColor, _theme.BgInset, roleColor);

            // Product name (Line 1)
            int textLeft = rect.X + _theme.Px(14);
            var nameRect = new Rectangle(textLeft, rect.Y + _theme.Px(5), Math.Max(_theme.Px(80), rightX - textLeft - _theme.Px(6)), _theme.Px(20));
            TextRenderer.DrawText(g, ep.DeviceName, _theme.FontBodyBold, nameRect, _theme.TextPrimary,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);

            // Port # + Hub depth + VID:PID (Line 2)
            string topo = ep.HubDepth == 0 ? "Direct Root Port" : $"⚠ External Hub (+{ep.HubDepth})";
            string subLine = $"Port #{ep.PortNumber}   •   {topo}   •   {ep.VidPid}";
            var subRect = new Rectangle(textLeft, rect.Y + _theme.Px(25), rect.Width - _theme.Px(22), _theme.Px(18));
            TextRenderer.DrawText(g, subLine, _theme.FontMono, subRect, ep.HubDepth > 0 ? _theme.StatusWarn : _theme.TextMuted,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
        }
    }

    private Color GetUsbRoleColor(UsbDeviceRole role) => role switch
    {
        UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle => _theme.AccentSecondary,
        UsbDeviceRole.Keyboard => _theme.AccentPrimary,
        UsbDeviceRole.Microphone or UsbDeviceRole.Audio => _theme.TierECore,
        UsbDeviceRole.Camera => _theme.StatusOk,
        UsbDeviceRole.GameController => _theme.TierLpECore,
        _ => _theme.TextSecondary
    };

    private static string FormatUsbRoleTag(UsbDeviceRole role) => role switch
    {
        UsbDeviceRole.Mouse => "МЫШЬ",
        UsbDeviceRole.GamingDongle => "РЕСИВЕР 4K/8K",
        UsbDeviceRole.Keyboard => "КЛАВИАТУРА",
        UsbDeviceRole.Microphone => "МИКРОФОН",
        UsbDeviceRole.Audio => "НАУШНИКИ / DAC",
        UsbDeviceRole.GameController => "ГЕЙМПАД",
        UsbDeviceRole.Camera => "КАМЕРА",
        UsbDeviceRole.Bluetooth => "BLUETOOTH",
        UsbDeviceRole.Storage => "НАКОПИТЕЛЬ",
        UsbDeviceRole.Hub => "USB ХАБ",
        _ => "USB"
    };

    private void DrawSettingLabel(Graphics g, string text, int x, Control target)
    {
        var r = new Rectangle(x, target.Top, _theme.Px(92), target.Height);
        TextRenderer.DrawText(g, text, _theme.FontBody, r, _theme.TextSecondary, TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
    }

    private void RecomputePending()
    {
        if (_isReadOnly)
        {
            HasPendingChanges = false;
            return;
        }

        bool rssChanged = _hasRssEditor && _cmbRssMode is not null && _cmbRssMode.SelectedIndex != 0;
        bool changed =
            rssChanged ||
            _tglMsi.Checked != _device.MsiEnabled ||
            GetSelectedMsiLimit() != _device.MsiLimit ||
            GetSelectedPolicy() != _device.IrqPolicy ||
            GetSelectedPriority() != _device.IrqPriority ||
            (_affinityGrid.AffinityMask == 0 ? (ulong?)null : _affinityGrid.AffinityMask) != _device.AffinityMask;

        if (HasPendingChanges != changed)
        {
            HasPendingChanges = changed;
            _btnRevert.Visible = changed;
            PerformCardLayout();
            Invalidate();
            PendingStateChanged?.Invoke(this, EventArgs.Empty);
        }
    }

    private int? GetSelectedMsiLimit()
    {
        int idx = _cmbMsiLimit.SelectedIndex;
        return idx >= 0 && idx < MsiLimitOptions.Length ? MsiLimitOptions[idx] : null;
    }

    private IrqPolicy GetSelectedPolicy() =>
        _cmbPolicy.SelectedItem is IrqPolicy p ? p : _device.IrqPolicy;

    private IrqPriority GetSelectedPriority() =>
        _cmbPriority.SelectedItem is IrqPriority pr ? pr : _device.IrqPriority;

    private static string FormatCategoryShort(DeviceCategory cat) => cat switch
    {
        DeviceCategory.Gpu => "GPU",
        DeviceCategory.UsbXhci => "USB xHCI",
        DeviceCategory.Network => "NIC",
        DeviceCategory.Audio => "AUDIO",
        DeviceCategory.Storage => "NVMe / SATA",
        _ => "PCI"
    };

    private static string FormatShortSpeed(UsbNegotiatedSpeed s) => s switch
    {
        UsbNegotiatedSpeed.SuperSpeedPlus20Gbps => "USB 3.2 • 20G",
        UsbNegotiatedSpeed.SuperSpeedPlus10Gbps => "USB 3.2 • 10G",
        UsbNegotiatedSpeed.SuperSpeed5Gbps => "USB 3.0 • 5G",
        UsbNegotiatedSpeed.HighSpeed480Mbps => "USB 2.0 • 480M",
        UsbNegotiatedSpeed.FullSpeed12Mbps => "USB 1.1 • 12M",
        UsbNegotiatedSpeed.LowSpeed => "USB 1.0 • 1.5M",
        _ => "USB"
    };

    private Color GetCategoryAccentColor() => _device.Category switch
    {
        DeviceCategory.Gpu => _theme.TierECore,
        DeviceCategory.UsbXhci => _theme.AccentSecondary,
        DeviceCategory.Network => _theme.AccentPrimary,
        DeviceCategory.Audio => _theme.TierLpECore,
        DeviceCategory.Storage => _theme.TextSecondary,
        _ => _theme.BorderSubtle
    };
}
