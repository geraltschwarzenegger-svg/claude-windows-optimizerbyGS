using System.Globalization;
using System.Security.Principal;
using System.Text;
using Exovance.Core;
using Exovance.Diagnostics;
using Exovance.Diagnostics.RawInput;
using Exovance.Diagnostics.Xhci;
using Exovance.Optimization;
using Exovance.Recovery;
using Exovance.Windows;

namespace Exovance.UI;

public sealed class MainForm : Form
{
    private DpiTheme _theme;
    private ExovanceColorPalette _palette = ExovanceColorPalette.RoyalCarbonGold;
    private UiLanguage _language = UiLanguage.Ru;
    private readonly IHardwareSystemScanner _scanner;
    private readonly IStateStore _stateStore;
    private readonly UnifiedOptimizationPlanner _planner = new();

    private HardwareSystemSnapshot? _snapshot;
    private CoreMapSnapshot? _liveCoreMap;
    private RawInputMonitorWorker? _rawWorker;
    private DeviceCategory? _activeCategoryFilter;
    private readonly System.Windows.Forms.Timer _hotplugDebounceTimer;

    private readonly List<DeviceCardControl> _deviceCards = new();
    private readonly List<XhciVisualCardControl> _xhciCards = new();

    // Custom-painted Obsidian Studio Header & Action Bar (ZERO classic white Win32 controls!)
    private Panel _headerPanel = null!;
    private ExovanceDropdown _profileSelector = null!;
    private ExovanceButton _btnApplyPending = null!;
    private ExovanceButton _btnAutoPreview = null!;
    private ExovanceButton _btnAudit = null!;
    private ExovanceButton _btnBackup = null!;
    private ExovanceButton _btnRestore = null!;
    private ExovanceButton _btnReset = null!;
    private ExovanceButton _btnExport = null!;
    private ExovanceButton _btnRefresh = null!;
    private ExovanceButton _btnTheme = null!;
    private ExovanceButton _btnLang = null!;

    // Custom Dark Segmented Navigation Bar + Deck Container (replaces white Win32 TabControl!)
    private ExovanceTabStrip _tabStrip = null!;
    private Panel _pageDeck = null!;
    private Panel _pageDevices = null!;
    private Panel _pageCoreMap = null!;
    private Panel _pageXhci = null!;
    private Panel _pageRawInput = null!;
    private Panel _pageNetwork = null!;

    // Devices page
    private Panel _filterBar = null!;
    private readonly List<(ExovanceButton Btn, DeviceCategory? Cat)> _filterButtons = new();
    private Panel _searchFrame = null!;
    private TextBox _searchBox = null!;
    private ExovanceDarkScrollPanel _devicesScrollHost = null!;

    // Core Map page
    private Panel _coreMapToolbar = null!;
    private ExovanceDropdown _coreMapModeSelector = null!;
    private Label _coreMapStatsLabel = null!;
    private ExovanceDarkScrollPanel _coreMapScrollHost = null!;
    private CoreMapControl _coreMapControl = null!;
    private TextBox _coreMapInspectorBox = null!;

    // xHCI Deep Inspector page
    private Label _xhciImodBanner = null!;
    private ExovanceDarkScrollPanel _xhciScrollHost = null!;

    // Raw Input & Network pages
    private Panel _rawTopPanel = null!;
    private ExovanceButton _btnToggleRaw = null!;
    private ExovanceDarkListView _rawListView = null!;
    private ExovanceDarkListView _networkListView = null!;
    private Panel _footerBar = null!;
    private string _footerText = string.Empty;

    public MainForm(IHardwareSystemScanner? scanner = null, IStateStore? stateStore = null)
    {
        AutoScaleMode = AutoScaleMode.None;
        _theme = new DpiTheme(DeviceDpi);
        _scanner = scanner ?? new WindowsHardwareSystemScanner();
        _stateStore = stateStore ?? new WindowsLiveStateStore();

        _hotplugDebounceTimer = new System.Windows.Forms.Timer { Interval = 900 };
        _hotplugDebounceTimer.Tick += async (_, _) =>
        {
            _hotplugDebounceTimer.Stop();
            await RefreshHardwareAsync();
        };

        Text = UiStrings.Get("AppTitle", _language);
        MinimumSize = new Size(940, 660);
        Size = new Size(_theme.Px(1240), _theme.Px(860));
        StartPosition = FormStartPosition.CenterScreen;
        BackColor = _theme.BgRoot;
        ForeColor = _theme.TextPrimary;
        KeyPreview = true;

        BuildShell();
        ApplyThemeAndLayout();
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        NativeDarkThemeApi.ApplyImmersiveDarkWindowChrome(Handle);
    }

    private void BuildShell()
    {
        // 1. Custom-Painted Studio Header + Telemetry HUD + Action Row
        _headerPanel = new Panel { Dock = DockStyle.Top };
        _headerPanel.Paint += PaintStudioHeader;

        _profileSelector = new ExovanceDropdown(_theme);

        _btnApplyPending = new ExovanceButton(_theme, "APPLY", ExovanceButtonVariant.PrimaryAccent) { Enabled = false };
        _btnApplyPending.Click += (_, _) => PreviewAndApplyManualEdits();

        _btnAutoPreview = new ExovanceButton(_theme, "AUTO OPTIMIZATION");
        _btnAutoPreview.Click += (_, _) => ShowAutoPlanPreview();

        _btnAudit = new ExovanceButton(_theme, "AUDIT");
        _btnAudit.Click += (_, _) => ShowAuditSummary();

        _btnBackup = new ExovanceButton(_theme, "BACKUP");
        _btnBackup.Click += (_, _) => CreateManualBackup();

        _btnRestore = new ExovanceButton(_theme, "RESTORE");
        _btnRestore.Click += (_, _) => RestoreFromBackupFile();

        _btnReset = new ExovanceButton(_theme, "RESET");
        _btnReset.Click += (_, _) => PreviewAndApplyReset();

        _btnExport = new ExovanceButton(_theme, "EXPORT");
        _btnExport.Click += (_, _) => ExportRedactedReport();

        _btnRefresh = new ExovanceButton(_theme, "REFRESH");
        _btnRefresh.Click += async (_, _) => await RefreshHardwareAsync();

        _btnTheme = new ExovanceButton(_theme, "Тема: Royal Gold");
        _btnTheme.Click += (_, _) =>
        {
            _palette = _palette == ExovanceColorPalette.RoyalCarbonGold
                ? ExovanceColorPalette.CobaltMoltenAmber
                : ExovanceColorPalette.RoyalCarbonGold;
            var old = _theme;
            _theme = new DpiTheme(DeviceDpi, _palette);
            _btnTheme.Text = _palette == ExovanceColorPalette.RoyalCarbonGold ? "Тема: Royal Gold" : "Тема: Cobalt";
            ApplyThemeAndLayout();
            old.Dispose();
        };

        _btnLang = new ExovanceButton(_theme, "RU / EN");
        _btnLang.Click += (_, _) =>
        {
            _language = _language == UiLanguage.Ru ? UiLanguage.En : UiLanguage.Ru;
            ApplyLocalizedText();
            ApplyThemeAndLayout();
        };

        _headerPanel.Controls.AddRange([
            _profileSelector, _btnApplyPending, _btnAutoPreview, _btnAudit,
            _btnBackup, _btnRestore, _btnReset, _btnExport, _btnRefresh, _btnTheme, _btnLang
        ]);

        // 2. Dark Segmented Tab Bar + Page Deck
        _tabStrip = new ExovanceTabStrip(_theme) { Dock = DockStyle.Top };
        _tabStrip.SelectedIndexChanged += (_, idx) => SwitchActivePage(idx);

        _pageDeck = new Panel { Dock = DockStyle.Fill, BackColor = _theme.BgRoot };
        _pageDevices = new Panel { Dock = DockStyle.Fill, Visible = true };
        _pageCoreMap = new Panel { Dock = DockStyle.Fill, Visible = false };
        _pageXhci = new Panel { Dock = DockStyle.Fill, Visible = false };
        _pageRawInput = new Panel { Dock = DockStyle.Fill, Visible = false };
        _pageNetwork = new Panel { Dock = DockStyle.Fill, Visible = false };

        // Page 0: Devices & IRQ Cards
        _filterBar = new Panel { Dock = DockStyle.Top };
        _filterBar.Paint += PaintFilterBarHud;

        (string Label, DeviceCategory? Cat)[] filterDefs =
        [
            ("All", null),
            ("GPU", DeviceCategory.Gpu),
            ("xHCI USB", DeviceCategory.UsbXhci),
            ("Network", DeviceCategory.Network),
            ("Audio", DeviceCategory.Audio),
            ("Storage", DeviceCategory.Storage)
        ];
        foreach (var (lbl, cat) in filterDefs)
        {
            var b = new ExovanceButton(_theme, lbl, ExovanceButtonVariant.FilterChip)
            {
                IsActiveChip = cat is null
            };
            b.Click += (_, _) =>
            {
                _activeCategoryFilter = cat;
                ApplyCardFilters();
            };
            _filterButtons.Add((b, cat));
            _filterBar.Controls.Add(b);
        }

        _searchFrame = new Panel();
        _searchFrame.Paint += (_, pe) =>
        {
            pe.Graphics.Clear(_theme.BgSurface);
            DpiTheme.FillAndDrawRounded(pe.Graphics, new Rectangle(0, 0, _searchFrame.Width - 1, _searchFrame.Height - 1),
                _theme.Px(7), _theme.BgControl, _theme.BorderSubtle, 1f);
            TextRenderer.DrawText(pe.Graphics, "⌕", _theme.FontBodyBold,
                new Rectangle(_theme.Px(6), 0, _theme.Px(20), _searchFrame.Height), _theme.TextSecondary,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
        };
        _searchBox = new TextBox
        {
            BorderStyle = BorderStyle.None,
            PlaceholderText = UiStrings.Get("SearchPlaceholder", _language)
        };
        _searchBox.TextChanged += (_, _) => ApplyCardFilters();
        _searchFrame.Controls.Add(_searchBox);
        _filterBar.Controls.Add(_searchFrame);

        _devicesScrollHost = new ExovanceDarkScrollPanel { Dock = DockStyle.Fill };
        _devicesScrollHost.Resize += (_, _) => LayoutDeviceCards();
        _pageDevices.Controls.Add(_devicesScrollHost);
        _pageDevices.Controls.Add(_filterBar);

        // Page 1: Interactive Core Map
        _coreMapToolbar = new Panel { Dock = DockStyle.Top };
        _coreMapModeSelector = new ExovanceDropdown(_theme);
        _coreMapModeSelector.SetItems(["Live Current IRQ Layout", "Preview: Standard Auto Plan", "Preview: Compact Auto Plan"], 0);
        _coreMapModeSelector.SelectedIndexChanged += (_, _) => RenderCoreMap();
        _coreMapStatsLabel = new Label { AutoSize = true, UseMnemonic = false };
        _coreMapToolbar.Controls.AddRange([_coreMapModeSelector, _coreMapStatsLabel]);

        _coreMapInspectorBox = CreateDarkInspectorBox();
        _coreMapInspectorBox.Dock = DockStyle.Bottom;

        _coreMapScrollHost = new ExovanceDarkScrollPanel { Dock = DockStyle.Fill };
        _coreMapControl = new CoreMapControl(_theme) { Dock = DockStyle.Top };
        _coreMapControl.SelectedCellChanged += (_, cell) => RenderSelectedCoreDetails(cell);
        _coreMapScrollHost.Controls.Add(_coreMapControl);
        _coreMapScrollHost.Resize += (_, _) => _coreMapControl.Width = Math.Max(_theme.Px(600), _coreMapScrollHost.ClientSize.Width - SystemInformation.VerticalScrollBarWidth - _theme.Px(6));

        _pageCoreMap.Controls.Add(_coreMapScrollHost);
        _pageCoreMap.Controls.Add(_coreMapInspectorBox);
        _pageCoreMap.Controls.Add(_coreMapToolbar);

        // Page 2: Deep xHCI Inspector
        _xhciImodBanner = new Label
        {
            Dock = DockStyle.Top,
            UseMnemonic = false,
            TextAlign = ContentAlignment.MiddleLeft,
            Text = "   🛡  " + XhciDiagnosticsAnalyzer.ImodUserModeHonestNote
        };
        _xhciScrollHost = new ExovanceDarkScrollPanel { Dock = DockStyle.Fill };
        _xhciScrollHost.Resize += (_, _) => LayoutXhciCards();
        _pageXhci.Controls.Add(_xhciScrollHost);
        _pageXhci.Controls.Add(_xhciImodBanner);

        // Page 3: Raw Input Worker (structured ExovanceDarkListView!)
        _rawTopPanel = new Panel { Dock = DockStyle.Top };
        _btnToggleRaw = new ExovanceButton(_theme, "START RAW INPUT", ExovanceButtonVariant.PrimaryAccent);
        _btnToggleRaw.Click += (_, _) => ToggleRawInput();
        _rawTopPanel.Controls.Add(_btnToggleRaw);

        _rawListView = new ExovanceDarkListView(_theme) { Dock = DockStyle.Fill };
        _rawListView.Columns.Add("MOUSE DEVICE", 210);
        _rawListView.Columns.Add("TIER", 90);
        _rawListView.Columns.Add("EFFECTIVE / PEAK HZ", 175);
        _rawListView.Columns.Add("VERIFIED xHCI CONTROLLER", 290);
        _rawListView.Columns.Add("MEDIAN / P95 / P99 / JITTER", 240);
        _rawListView.Columns.Add("SAMPLES (BATCHED / 0-DELTA)", 210);
        _pageRawInput.Controls.Add(_rawListView);
        _pageRawInput.Controls.Add(_rawTopPanel);

        // Page 4: Network & Driver Awareness (structured ExovanceDarkListView!)
        _networkListView = new ExovanceDarkListView(_theme) { Dock = DockStyle.Fill };
        _networkListView.Columns.Add("MODEL", 120);
        _networkListView.Columns.Add("ADAPTER", 280);
        _networkListView.Columns.Add("PE DRIVER (.SYS)", 190);
        _networkListView.Columns.Add("REGISTRY RSS", 215);
        _networkListView.Columns.Add("LIVE CIM (SOURCE=2)", 215);
        _networkListView.Columns.Add("DRIFT / DIAGNOSTICS", 260);
        _pageNetwork.Controls.Add(_networkListView);

        _pageDeck.Controls.AddRange([_pageDevices, _pageCoreMap, _pageXhci, _pageRawInput, _pageNetwork]);

        _footerBar = new Panel { Dock = DockStyle.Bottom };
        _footerBar.Paint += (_, pe) =>
        {
            pe.Graphics.Clear(_theme.BgSurface);
            pe.Graphics.DrawLine(_theme.PenBorder, 0, 0, _footerBar.Width, 0);
            var r = new Rectangle(_theme.Px(16), 0, Math.Max(40, _footerBar.Width - _theme.Px(32)), _footerBar.Height);
            TextRenderer.DrawText(pe.Graphics, _footerText, _theme.FontSmall, r, _theme.TextSecondary,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
        };

        Controls.Add(_pageDeck);
        Controls.Add(_tabStrip);
        Controls.Add(_headerPanel);
        Controls.Add(_footerBar);

        ApplyLocalizedText();
    }

    private TextBox CreateDarkInspectorBox()
    {
        var box = new TextBox
        {
            Multiline = true,
            ReadOnly = true,
            ScrollBars = ScrollBars.Vertical,
            WordWrap = false,
            BorderStyle = BorderStyle.None,
            BackColor = _theme.BgInset,
            ForeColor = _theme.TextPrimary
        };
        box.HandleCreated += (_, _) => NativeDarkThemeApi.ApplyDarkScrollbars(box.Handle);
        return box;
    }

    private void SwitchActivePage(int index)
    {
        Panel[] pages = [_pageDevices, _pageCoreMap, _pageXhci, _pageRawInput, _pageNetwork];
        for (int i = 0; i < pages.Length; i++)
        {
            pages[i].Visible = i == index;
        }
    }

    private void ApplyLocalizedText()
    {
        Text = UiStrings.Get("AppTitle", _language);
        _btnAutoPreview.Text = UiStrings.Get("BtnAuto", _language);
        _btnAudit.Text = UiStrings.Get("BtnAudit", _language);
        _btnBackup.Text = UiStrings.Get("BtnBackup", _language);
        _btnRestore.Text = UiStrings.Get("BtnRestore", _language);
        _btnReset.Text = UiStrings.Get("BtnReset", _language);
        _btnExport.Text = UiStrings.Get("BtnExport", _language);
        _btnRefresh.Text = UiStrings.Get("BtnRefresh", _language);
        _searchBox.PlaceholderText = UiStrings.Get("SearchPlaceholder", _language);
        _btnToggleRaw.Text = _rawWorker?.IsRunning == true
            ? UiStrings.Get("BtnStopRaw", _language)
            : UiStrings.Get("BtnStartRaw", _language);

        int devCount = _snapshot?.Devices.Count ?? 0;
        int xhciCount = _snapshot?.Usb.Controllers.Count ?? 0;
        int nicCount = _snapshot?.NetworkAdapters.Count(n => !n.IsVirtual) ?? 0;

        _tabStrip.SetTabs([
            devCount > 0 ? $"{UiStrings.Get("TabDevices", _language)} ({devCount})" : UiStrings.Get("TabDevices", _language),
            UiStrings.Get("TabCoreMap", _language),
            xhciCount > 0 ? $"{UiStrings.Get("TabXhci", _language)} ({xhciCount})" : UiStrings.Get("TabXhci", _language),
            UiStrings.Get("TabRawInput", _language),
            nicCount > 0 ? $"{UiStrings.Get("TabNetwork", _language)} ({nicCount})" : UiStrings.Get("TabNetwork", _language)
        ]);

        UpdatePendingApplyButtonText();

        int prevIdx = Math.Max(0, _profileSelector.SelectedIndex);
        _profileSelector.SetItems([
            UiStrings.Get("ProfileStandard", _language),
            UiStrings.Get("ProfileCompact", _language)
        ], prevIdx);

        if (_snapshot is null)
        {
            _footerText = UiStrings.Get("StatusReady", _language);
            _footerBar.Invalidate();
        }
        _headerPanel.Invalidate();
    }

    private void PaintStudioHeader(object? sender, PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgSurface);

        int pad = _theme.Px(18);
        // Brand emblem bar + Wordmark
        var markRect = new Rectangle(pad, _theme.Px(14), _theme.Px(10), _theme.Px(22));
        DpiTheme.FillAndDrawRounded(g, markRect, _theme.Px(3), _theme.AccentSecondary, Color.Transparent, 0f);

        TextRenderer.DrawText(g, "EXOVANCE", _theme.FontHero, new Point(pad + _theme.Px(16), _theme.Px(12)), _theme.TextPrimary, TextFormatFlags.NoPrefix);
        int exoW = TextRenderer.MeasureText("EXOVANCE", _theme.FontHero).Width;
        TextRenderer.DrawText(g, "DEVICE TWEAKER  /  3.0", _theme.FontBodyBold, new Point(pad + _theme.Px(24) + exoW, _theme.Px(17)), _theme.AccentSecondary, TextFormatFlags.NoPrefix);

        TextRenderer.DrawText(g, UiStrings.Get("Subtitle", _language), _theme.FontSmall, new Point(pad, _theme.Px(40)), _theme.TextSecondary, TextFormatFlags.NoPrefix);

        // Right-aligned PMv2 & Elevation Badges
        bool isPmV2 = IsHandleCreated && NativeUserAndDpiApi.IsWindowPerMonitorV2(Handle);
        bool isAdmin = IsProcessElevated();
        int dpiPct = (int)Math.Round(DeviceDpi * 100.0 / 96.0);
        int bx = _headerPanel.Width - pad;

        string adminTxt = isAdmin ? UiStrings.Get("AdminBadge", _language).ToUpperInvariant() : UiStrings.Get("ReadOnlyBadge", _language).ToUpperInvariant();
        int aw = TextRenderer.MeasureText(adminTxt, _theme.FontBadge).Width + _theme.Px(14);
        bx -= aw;
        _theme.DrawPillBadge(g, adminTxt, bx, _theme.Px(15), isAdmin ? _theme.StatusOk : _theme.StatusWarn,
            isAdmin ? Color.FromArgb(14, 42, 34) : Color.FromArgb(42, 28, 12), isAdmin ? _theme.AccentPrimaryDim : _theme.StatusWarn);
        bx -= _theme.Px(8);

        string dpiTxt = $"{(isPmV2 ? "PMv2" : "DPI")} {dpiPct}%  •  .NET 10";
        int dw = TextRenderer.MeasureText(dpiTxt, _theme.FontBadge).Width + _theme.Px(14);
        bx -= dw;
        _theme.DrawPillBadge(g, dpiTxt, bx, _theme.Px(15), _theme.AccentSecondary, Color.FromArgb(14, 28, 46), _theme.AccentSecondary);

        // Hardware Telemetry Strip (SMT | Hybrid | CPPC | Dual CCD | Core 0 | Collisions | MSI)
        if (_snapshot is not null)
        {
            var cpu = _snapshot.Cpu;
            int ty = _theme.Px(64);
            int tx = pad;

            void DrawStat(string key, string val, Color valColor)
            {
                TextRenderer.DrawText(g, key, _theme.FontSmall, new Point(tx, ty), _theme.TextSecondary, TextFormatFlags.NoPrefix);
                tx += TextRenderer.MeasureText(key, _theme.FontSmall).Width + _theme.Px(2);
                TextRenderer.DrawText(g, val, _theme.FontBodyBold, new Point(tx, ty - _theme.Px(1)), valColor, TextFormatFlags.NoPrefix);
                tx += TextRenderer.MeasureText(val, _theme.FontBodyBold).Width + _theme.Px(16);
            }

            DrawStat("CPU:", $"{cpu.BrandName} ({cpu.TotalPhysicalCores}C/{cpu.TotalLogicalCount}T)", _theme.TextPrimary);
            DrawStat("SMT:", cpu.HasSmt ? "On" : "Off", cpu.HasSmt ? _theme.AccentPrimary : _theme.TextSecondary);
            DrawStat("Hybrid:", cpu.IsHybrid ? (cpu.HasLowPowerECores ? "P+E+LP-E" : "P+E") : "Off", cpu.IsHybrid ? _theme.TierPCore : _theme.TextSecondary);
            DrawStat("Dual CCD:", cpu.IsDualCcd || cpu.IsMultiCcd ? $"On ({cpu.CcdDomains.Count})" : "Off", (cpu.IsDualCcd || cpu.IsMultiCcd) ? _theme.AccentPrimary : _theme.TextSecondary);

            if (_liveCoreMap is not null)
            {
                DrawStat("Core 0:", $"{_liveCoreMap.Core0DeviceCount} pinned", _liveCoreMap.Core0DeviceCount == 0 ? _theme.StatusOk : _theme.StatusWarn);
                DrawStat("Collisions:", $"{_liveCoreMap.CollisionCoreCount} core(s)", _liveCoreMap.CollisionCoreCount == 0 ? _theme.StatusOk : _theme.StatusCritical);
            }
        }
    }

    private void PaintFilterBarHud(object? sender, PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgRoot);
        int maxW = _theme.Px(960);
        int barW = Math.Clamp(_filterBar.Width - _theme.Px(28), _theme.Px(580), maxW);
        int barX = Math.Max(_theme.Px(14), (_filterBar.Width - barW) / 2);
        var well = new Rectangle(barX, _theme.Px(6), barW, _filterBar.Height - _theme.Px(10));
        DpiTheme.FillAndDrawRounded(g, well, _theme.Px(10), _theme.BgSurface, _theme.BorderInset, 1f);
    }

    private void ApplyThemeAndLayout()
    {
        SuspendLayout();
        try
        {
            BackColor = _theme.BgRoot;
            ForeColor = _theme.TextPrimary;
            _pageDeck.BackColor = _theme.BgRoot;

            int pad = _theme.Px(18);
            int maxRight = Math.Max(_theme.Px(780), ClientSize.Width - pad);
            int btnH = _theme.Px(31);
            int gap = _theme.Px(8);
            int curX = pad;
            int curY = _theme.Px(90);

            _profileSelector.UpdateTheme(_theme);
            _profileSelector.SetBounds(curX, curY, _theme.Px(245), btnH);
            curX += _profileSelector.Width + _theme.Px(6);

            ExovanceButton[] toolbarBtns = [_btnApplyPending, _btnAutoPreview, _btnAudit, _btnBackup, _btnRestore, _btnReset, _btnExport, _btnRefresh, _btnTheme, _btnLang];
            foreach (var btn in toolbarBtns)
            {
                btn.UpdateTheme(_theme);
                int w = Math.Max(_theme.Px(64), TextRenderer.MeasureText(btn.Text, _theme.FontBodyBold).Width + _theme.Px(18));
                if (curX + w > maxRight && curX > pad)
                {
                    curX = pad;
                    curY += btnH + _theme.Px(6);
                }
                btn.SetBounds(curX, curY, w, btnH);
                curX += w + _theme.Px(6);
            }

            _headerPanel.Height = curY + btnH + _theme.Px(12);
            _headerPanel.Invalidate();

            _tabStrip.Height = _theme.Px(44);
            _tabStrip.UpdateTheme(_theme);

            // Centered Filter bar aligned to the exact MaxCardWidth spine!
            _filterBar.Height = _theme.Px(48);
            int maxSpineW = _theme.Px(960);
            int spineW = Math.Clamp(ClientSize.Width - _theme.Px(28), _theme.Px(580), maxSpineW);
            int spineLeft = Math.Max(_theme.Px(14), (ClientSize.Width - spineW) / 2);
            int fx = spineLeft + _theme.Px(12);
            foreach (var (b, cat) in _filterButtons)
            {
                b.UpdateTheme(_theme);
                b.IsActiveChip = _activeCategoryFilter == cat;
                int bw = Math.Max(_theme.Px(58), TextRenderer.MeasureText(b.Text, _theme.FontSmall).Width + _theme.Px(22));
                b.SetBounds(fx, _theme.Px(12), bw, _theme.Px(26));
                fx += bw + _theme.Px(6);
            }

            _searchBox.Font = _theme.FontBody;
            _searchBox.BackColor = _theme.BgControl;
            _searchBox.ForeColor = _theme.TextPrimary;
            int searchW = Math.Max(_theme.Px(180), spineLeft + spineW - fx - _theme.Px(22));
            _searchFrame.SetBounds(fx + _theme.Px(10), _theme.Px(11), searchW, _theme.Px(28));
            _searchBox.SetBounds(_theme.Px(26), _theme.Px(5), searchW - _theme.Px(34), _theme.Px(18));
            _filterBar.Invalidate();

            _devicesScrollHost.BackColor = _theme.BgRoot;
            _xhciScrollHost.BackColor = _theme.BgRoot;

            // Core Map page
            _coreMapToolbar.BackColor = _theme.BgSurface;
            _coreMapToolbar.Height = _theme.Px(44);
            _coreMapModeSelector.UpdateTheme(_theme);
            _coreMapModeSelector.SetBounds(_theme.Px(16), _theme.Px(8), _theme.Px(260), _theme.Px(28));
            _coreMapStatsLabel.Font = _theme.FontBodyBold;
            _coreMapStatsLabel.Location = new Point(_coreMapModeSelector.Right + _theme.Px(16), _theme.Px(13));
            _coreMapInspectorBox.Font = _theme.FontMono;
            _coreMapInspectorBox.BackColor = _theme.BgInset;
            _coreMapInspectorBox.ForeColor = _theme.TextPrimary;
            _coreMapInspectorBox.Height = _theme.Px(126);
            _coreMapScrollHost.BackColor = _theme.BgRoot;
            _coreMapControl.UpdateTheme(_theme);

            // xHCI banner
            _xhciImodBanner.Font = _theme.FontSmall;
            _xhciImodBanner.BackColor = _theme.BgInset;
            _xhciImodBanner.ForeColor = _theme.AccentPrimary;
            _xhciImodBanner.Height = _theme.Px(30);

            // Raw Input & Network ListViews
            _rawTopPanel.BackColor = _theme.BgRoot;
            _rawTopPanel.Height = _theme.Px(48);
            _btnToggleRaw.UpdateTheme(_theme);
            _btnToggleRaw.SetBounds(_theme.Px(16), _theme.Px(9), _theme.Px(185), _theme.Px(30));
            _rawListView.UpdateTheme(_theme);
            _networkListView.UpdateTheme(_theme);

            _footerBar.Height = _theme.Px(28);
            _footerBar.Invalidate();

            foreach (var card in _deviceCards) card.UpdateTheme(_theme);
            LayoutDeviceCards();

            foreach (var xCard in _xhciCards) xCard.UpdateTheme(_theme);
            LayoutXhciCards();
        }
        finally
        {
            ResumeLayout(performLayout: true);
        }
    }

    protected override void WndProc(ref Message m)
    {
        base.WndProc(ref m);
        if (m.Msg == (int)NativeUserAndDpiApi.WmDeviceChange && IsHandleCreated && !IsDisposed)
        {
            _hotplugDebounceTimer.Stop();
            _hotplugDebounceTimer.Start();
        }
    }

    protected override void OnDpiChanged(DpiChangedEventArgs e)
    {
        base.OnDpiChanged(e);
        var oldTheme = _theme;
        _theme = new DpiTheme(e.DeviceDpiNew, _palette);
        ApplyThemeAndLayout();
        oldTheme.Dispose();
    }

    protected override void OnResize(EventArgs e)
    {
        base.OnResize(e);
        if (_theme is not null && IsHandleCreated)
        {
            ApplyThemeAndLayout();
        }
    }

    protected override async void OnShown(EventArgs e)
    {
        base.OnShown(e);
        ApplyThemeAndLayout();
        if (_snapshot is null)
        {
            await RefreshHardwareAsync();
        }
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (e.KeyCode == Keys.F5)
        {
            _ = RefreshHardwareAsync();
            e.Handled = true;
        }
    }

    public async Task RefreshHardwareAsync()
    {
        _footerText = UiStrings.Get("StatusScanning", _language);
        _footerBar.Invalidate();
        _btnRefresh.Enabled = false;
        try
        {
            var snap = await Task.Run(() => _scanner.Scan());
            LoadSnapshotIntoUi(snap);
        }
        finally
        {
            _btnRefresh.Enabled = true;
        }
    }

    public void LoadSnapshotIntoUi(HardwareSystemSnapshot snap)
    {
        ArgumentNullException.ThrowIfNull(snap);
        _snapshot = snap;
        _liveCoreMap = CoreMapAnalyzer.BuildFromLiveDevices(snap.Cpu, snap.Devices);

        ApplyLocalizedText();
        RebuildDeviceCards(snap);
        RenderCoreMap();
        RebuildXhciCards(snap);
        RenderNetworkInspector(snap);
        _headerPanel.Invalidate();

        _footerText =
            $"Ready — {snap.Devices.Count} hardware endpoints  •  xHCI Controllers: {snap.Usb.Controllers.Count} (Alerts: {snap.Usb.Controllers.Sum(c => c.Findings.Count)})  •  " +
            $"Physical NICs: {snap.NetworkAdapters.Count(n => !n.IsVirtual)} (Virtual isolated: {snap.NetworkAdapters.Count(n => n.IsVirtual)})";
        _footerBar.Invalidate();
    }

    private void RebuildDeviceCards(HardwareSystemSnapshot snap)
    {
        int savedScroll = -_devicesScrollHost.AutoScrollPosition.Y;
        _devicesScrollHost.SuspendLayout();
        try
        {
            _devicesScrollHost.AutoScrollPosition = Point.Empty;
            _devicesScrollHost.AutoScrollMinSize = Size.Empty;

            foreach (var old in _deviceCards)
            {
                _devicesScrollHost.Controls.Remove(old);
                old.Dispose();
            }
            _deviceCards.Clear();

            foreach (var dev in snap.Devices)
            {
                var card = new DeviceCardControl(_theme, dev, snap.Cpu.Group0Cpus);
                card.PendingStateChanged += (_, _) =>
                {
                    UpdatePendingApplyButtonText();
                    LayoutDeviceCards();
                };
                _deviceCards.Add(card);
                _devicesScrollHost.Controls.Add(card);
            }
        }
        finally
        {
            _devicesScrollHost.ResumeLayout(performLayout: false);
        }

        UpdatePendingApplyButtonText();
        ApplyCardFilters();

        if (savedScroll > 0)
        {
            int maxScroll = Math.Max(0, _devicesScrollHost.AutoScrollMinSize.Height - _devicesScrollHost.ClientSize.Height);
            _devicesScrollHost.AutoScrollPosition = new Point(0, Math.Min(savedScroll, maxScroll));
            LayoutDeviceCards();
        }
    }

    private void ApplyCardFilters()
    {
        string q = _searchBox.Text.Trim();
        foreach (var (b, cat) in _filterButtons)
        {
            b.IsActiveChip = _activeCategoryFilter == cat;
        }

        _devicesScrollHost.AutoScrollPosition = Point.Empty;
        foreach (var card in _deviceCards)
        {
            bool catOk = !_activeCategoryFilter.HasValue || card.Device.Category == _activeCategoryFilter.Value;
            bool textOk = string.IsNullOrEmpty(q) ||
                          card.Device.FriendlyName.Contains(q, StringComparison.OrdinalIgnoreCase) ||
                          card.Device.InstanceId.Contains(q, StringComparison.OrdinalIgnoreCase);
            card.Visible = catOk && textOk;
        }

        LayoutDeviceCards();
    }

    private void LayoutDeviceCards()
    {
        int pad = _theme.Px(14);
        int availW = Math.Max(_theme.Px(600), _devicesScrollHost.ClientSize.Width - (pad * 2));
        int cardW = Math.Min(_theme.Px(960), availW);
        int cardX = Math.Max(pad, (_devicesScrollHost.ClientSize.Width - cardW) / 2);

        // Unshifted logical content height + negative scroll offset = rock-solid WinForms AutoScroll that NEVER disappears!
        int scrollOffset = _devicesScrollHost.AutoScrollPosition.Y;
        int logicalY = _theme.Px(10);

        _devicesScrollHost.SuspendLayout();
        try
        {
            foreach (var card in _deviceCards)
            {
                if (!card.Visible) continue;
                if (card.Width != cardW)
                {
                    card.Width = cardW;
                }
                card.Location = new Point(cardX, logicalY + scrollOffset);
                logicalY += card.Height + _theme.Px(14);
            }

            _devicesScrollHost.AutoScrollMinSize = new Size(0, logicalY + _theme.Px(12));
        }
        finally
        {
            _devicesScrollHost.ResumeLayout(performLayout: false);
        }
    }

    private void RebuildXhciCards(HardwareSystemSnapshot snap)
    {
        int savedScroll = -_xhciScrollHost.AutoScrollPosition.Y;
        _xhciScrollHost.SuspendLayout();
        try
        {
            _xhciScrollHost.AutoScrollPosition = Point.Empty;
            _xhciScrollHost.AutoScrollMinSize = Size.Empty;

            foreach (var old in _xhciCards)
            {
                _xhciScrollHost.Controls.Remove(old);
                old.Dispose();
            }
            _xhciCards.Clear();

            foreach (var ctrl in snap.Usb.Controllers)
            {
                var card = new XhciVisualCardControl(_theme, ctrl);
                _xhciCards.Add(card);
                _xhciScrollHost.Controls.Add(card);
            }
        }
        finally
        {
            _xhciScrollHost.ResumeLayout(performLayout: false);
        }

        LayoutXhciCards();
        if (savedScroll > 0)
        {
            int maxScroll = Math.Max(0, _xhciScrollHost.AutoScrollMinSize.Height - _xhciScrollHost.ClientSize.Height);
            _xhciScrollHost.AutoScrollPosition = new Point(0, Math.Min(savedScroll, maxScroll));
            LayoutXhciCards();
        }
    }

    private void LayoutXhciCards()
    {
        int pad = _theme.Px(14);
        int availW = Math.Max(_theme.Px(600), _xhciScrollHost.ClientSize.Width - (pad * 2));
        int cardW = Math.Min(_theme.Px(960), availW);
        int cardX = Math.Max(pad, (_xhciScrollHost.ClientSize.Width - cardW) / 2);

        int scrollOffset = _xhciScrollHost.AutoScrollPosition.Y;
        int logicalY = _theme.Px(12);

        _xhciScrollHost.SuspendLayout();
        try
        {
            foreach (var card in _xhciCards)
            {
                if (card.Width != cardW)
                {
                    card.Width = cardW;
                }
                card.Location = new Point(cardX, logicalY + scrollOffset);
                logicalY += card.Height + _theme.Px(14);
            }

            _xhciScrollHost.AutoScrollMinSize = new Size(0, logicalY + _theme.Px(12));
        }
        finally
        {
            _xhciScrollHost.ResumeLayout(performLayout: false);
        }
    }

    private void RenderNetworkInspector(HardwareSystemSnapshot snap)
    {
        _networkListView.BeginUpdate();
        try
        {
            _networkListView.Items.Clear();
            foreach (var nic in snap.NetworkAdapters.OrderBy(n => n.IsVirtual).ThenBy(n => n.FriendlyName, StringComparer.OrdinalIgnoreCase))
            {
                string regStr = nic.IsVirtual
                    ? "—"
                    : $"En={nic.RegistryRss.Enabled}, P={nic.RegistryRss.Profile}, B={nic.RegistryRss.BaseProcessor}..{nic.RegistryRss.MaxProcessor}, Q={nic.RegistryRss.NumQueues}";
                string liveStr = nic.LiveCimRss is null
                    ? "—"
                    : $"En={nic.LiveCimRss.Enabled}, P={nic.LiveCimRss.Profile}, B={nic.LiveCimRss.BaseProcessor}..{nic.LiveCimRss.MaxProcessor}, Q={nic.LiveCimRss.NumQueues}";
                string diag = nic.IsVirtual
                    ? $"Virtual isolated ({nic.VirtualReason})"
                    : nic.HasRssDrift
                        ? "⚠ " + string.Join(" | ", nic.RssDriftDetails)
                        : (nic.IsModdedDriverLikely ? "✓ Modded NetAdapterCx" : "✓ Aligned");

                var item = new ListViewItem([
                    nic.IsVirtual ? "VIRTUAL" : nic.DriverModel.ToString(),
                    nic.FriendlyName,
                    $"{nic.DriverFileName} ({nic.DriverVersion})",
                    regStr,
                    liveStr,
                    diag
                ]);

                item.ForeColor = nic.IsVirtual
                    ? _theme.TextMuted
                    : (nic.HasRssDrift ? _theme.StatusWarn : _theme.AccentPrimary);
                _networkListView.Items.Add(item);
            }
        }
        finally
        {
            _networkListView.EndUpdate();
        }
    }

    private void UpdatePendingApplyButtonText()
    {
        int pendingCount = _deviceCards.Count(c => c.HasPendingChanges);
        _btnApplyPending.Text = pendingCount > 0
            ? $"{UiStrings.Get("BtnApply", _language)} ({pendingCount})"
            : UiStrings.Get("BtnApply", _language);
        _btnApplyPending.Enabled = pendingCount > 0;
    }

    private void PreviewAndApplyManualEdits()
    {
        if (_snapshot is null) return;
        var edits = _deviceCards.Where(c => c.HasPendingChanges).Select(c => c.GetPendingEdit()).ToList();
        if (edits.Count == 0) return;

        var build = ManualEditPlanBuilder.BuildPlan(
            Guid.NewGuid().ToString("N"),
            _snapshot.Cpu.Group0LogicalCount,
            edits,
            _snapshot.CurrentRegistryStates,
            _snapshot.Cpu.IsHybrid);

        if (!build.IsValid || build.Plan is null)
        {
            MessageBox.Show(
                this,
                "Validation blocked before write:\n\n" + string.Join("\n", build.ValidationErrors),
                "Exovance Validation",
                MessageBoxButtons.OK,
                MessageBoxIcon.Warning);
            return;
        }

        OpenPlanDiffAndRefreshIfApplied(build.Plan, $"{_snapshot.Cpu.BrandName} ({_snapshot.Cpu.TotalPhysicalCores}C/{_snapshot.Cpu.TotalLogicalCount}T)", build.ValidationWarnings);
    }

    private void ShowAutoPlanPreview()
    {
        if (_snapshot is null) return;
        var profile = _profileSelector.SelectedIndex == 1 ? OptimizationProfile.Compact : OptimizationProfile.Standard;
        var result = _planner.BuildPlan(
            Guid.NewGuid().ToString("N"),
            profile,
            _snapshot.Cpu,
            _snapshot.Devices,
            _snapshot.CurrentRegistryStates);

        var warnings = string.IsNullOrWhiteSpace(result.ProfileComparisonNote)
            ? Array.Empty<string>()
            : new[] { result.ProfileComparisonNote };

        OpenPlanDiffAndRefreshIfApplied(result.ExecutionPlan, result.TopologySummary, warnings);
    }

    private void PreviewAndApplyReset()
    {
        if (_snapshot is null) return;
        var plan = ResetToDefaultsPlanner.BuildResetPlan(
            Guid.NewGuid().ToString("N"),
            _snapshot.Devices,
            _snapshot.CurrentRegistryStates);

        OpenPlanDiffAndRefreshIfApplied(plan, _snapshot.Cpu.BrandName, Array.Empty<string>());
    }

    private void OpenPlanDiffAndRefreshIfApplied(ExecutionPlan plan, string topoSummary, IReadOnlyList<string> warnings)
    {
        using var dlg = new PlanDiffPreviewDialog(plan, _stateStore, IsProcessElevated(), topoSummary, warnings);
        if (dlg.ShowDialog(this) == DialogResult.OK)
        {
            _ = RefreshHardwareAsync();
        }
    }

    private void ShowAuditSummary()
    {
        if (_snapshot is null) return;
        var profile = _profileSelector.SelectedIndex == 1 ? OptimizationProfile.Compact : OptimizationProfile.Standard;
        var report = AutoAuditEngine.Generate(
            _planner,
            profile,
            _snapshot.Cpu,
            _snapshot.Devices,
            _snapshot.CurrentRegistryStates);

        var sb = new StringBuilder();
        sb.AppendLine(CultureInfo.InvariantCulture, $"Audit vs {report.ComparedProfile}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"Topology: {report.TopologySummary}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"Aligned: {report.AlignedDevices}/{report.TotalDevicesEvaluated} | Drift: {report.DriftDevices}");
        sb.AppendLine();
        foreach (var f in report.Findings.Where(x => !x.IsAligned).Take(10))
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"• [{f.Category}] {f.FriendlyName}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"  Recommended: {f.RecommendedSummary}");
        }

        MessageBox.Show(this, sb.ToString(), "Exovance Auto Audit", MessageBoxButtons.OK, MessageBoxIcon.Information);
    }

    private void CreateManualBackup()
    {
        if (_snapshot is null) return;
        using var sfd = new SaveFileDialog
        {
            Title = "Save Exovance JSON Backup",
            Filter = "Exovance Backup (*.json)|*.json",
            FileName = $"exovance-backup-{DateTime.UtcNow:yyyyMMdd-HHmmss}.json"
        };
        if (sfd.ShowDialog(this) != DialogResult.OK) return;

        var targets = _snapshot.CurrentRegistryStates.Keys
            .Select(k => k.Split('|'))
            .Where(p => p.Length >= 5)
            .Select(p => new SettingTarget(p[1], p[2], p[3], Enum.Parse<OperationKind>(p[0]), int.Parse(p[4][1..], CultureInfo.InvariantCulture)))
            .ToList();

        var doc = BackupSnapshotSerializer.Capture("ManualBackup", targets, _stateStore);
        File.WriteAllText(sfd.FileName, BackupSnapshotSerializer.Serialize(doc));
        MessageBox.Show(this, $"Backup saved ({doc.Entries.Count} entries):\n{sfd.FileName}", "Exovance Backup", MessageBoxButtons.OK, MessageBoxIcon.Information);
    }

    private void RestoreFromBackupFile()
    {
        using var ofd = new OpenFileDialog
        {
            Title = "Select Exovance JSON Backup to Restore",
            Filter = "Exovance Backup (*.json)|*.json"
        };
        if (ofd.ShowDialog(this) != DialogResult.OK) return;

        try
        {
            var json = File.ReadAllText(ofd.FileName);
            var doc = BackupSnapshotSerializer.Deserialize(json);
            var plan = BackupSnapshotSerializer.BuildRestorePlan(doc, _stateStore);
            OpenPlanDiffAndRefreshIfApplied(plan, $"Backup '{doc.Label}' ({doc.CapturedAtUtc:u})", Array.Empty<string>());
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, $"Invalid backup file:\n{ex.Message}", "Exovance Restore Error", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
    }

    private void ExportRedactedReport()
    {
        if (_snapshot is null) return;
        using var sfd = new SaveFileDialog
        {
            Title = "Export Privacy-Safe Redacted Diagnostic Report",
            Filter = "Text Report (*.txt)|*.txt",
            FileName = $"exovance-diagnostics-{DateTime.UtcNow:yyyyMMdd-HHmmss}.txt"
        };
        if (sfd.ShowDialog(this) != DialogResult.OK) return;

        var text = RedactedDiagnosticsExporter.ExportSummary(_snapshot);
        File.WriteAllText(sfd.FileName, text, Encoding.UTF8);
        MessageBox.Show(this, $"Redacted report exported:\n{sfd.FileName}", "Exovance Diagnostics", MessageBoxButtons.OK, MessageBoxIcon.Information);
    }

    private void ToggleRawInput()
    {
        if (_rawWorker?.IsRunning == true)
        {
            _rawWorker.StopMonitoring();
            _btnToggleRaw.Text = UiStrings.Get("BtnStartRaw", _language);
            return;
        }

        _rawWorker?.Dispose();
        _rawWorker = new RawInputMonitorWorker(_snapshot?.Usb.Controllers);
        _rawWorker.SnapshotUpdated += snap =>
        {
            if (IsDisposed || !IsHandleCreated) return;
            BeginInvoke(() => RenderRawInputSnapshot(snap));
        };
        _rawWorker.StartMonitoring();
        _btnToggleRaw.Text = UiStrings.Get("BtnStopRaw", _language);
    }

    private void RenderRawInputSnapshot(RawInputSnapshot snap)
    {
        _rawListView.BeginUpdate();
        try
        {
            _rawListView.Items.Clear();
            foreach (var d in snap.Devices)
            {
                var item = new ListViewItem([
                    d.FriendlyName,
                    d.StableTier.ToString(),
                    $"{d.EffectiveHz:0.0} Hz  (Peak {d.PeakHz:0.0})",
                    d.IsSourceVerified ? $"✓ {d.BoundXhciName ?? d.BoundXhciInstanceId}" : "Unverified",
                    $"{d.MedianIntervalMs:0.000} / {d.P95IntervalMs:0.000} / {d.P99IntervalMs:0.000} / ±{d.JitterMs:0.000} ms",
                    $"{d.TotalSamples} ({d.BatchedPacketsCount} batched, {d.ZeroDeltaFilteredCount} zero)"
                ]);
                item.ForeColor = d.EffectiveHz >= 2000 ? _theme.StatusWarn : _theme.AccentPrimary;
                _rawListView.Items.Add(item);
            }
        }
        finally
        {
            _rawListView.EndUpdate();
        }

        if (_snapshot is not null && snap.Devices.Any(d => d.IsSourceVerified && d.EffectiveHz >= 100.0))
        {
            var mergedUsb = XhciLiveTelemetryMerger.MergeAndReanalyze(_snapshot.Usb, snap);
            _snapshot = _snapshot with { Usb = mergedUsb };
            RebuildXhciCards(_snapshot);
        }
    }

    private void RenderCoreMap()
    {
        if (_snapshot is null) return;
        CoreMapSnapshot mapSnap;
        if (_coreMapModeSelector.SelectedIndex == 1)
        {
            var std = _planner.BuildPlan("preview-std", OptimizationProfile.Standard, _snapshot.Cpu, _snapshot.Devices, _snapshot.CurrentRegistryStates);
            mapSnap = CoreMapAnalyzer.BuildFromPlannedDecisions(_snapshot.Cpu, std);
        }
        else if (_coreMapModeSelector.SelectedIndex == 2)
        {
            var cmp = _planner.BuildPlan("preview-cmp", OptimizationProfile.Compact, _snapshot.Cpu, _snapshot.Devices, _snapshot.CurrentRegistryStates);
            mapSnap = CoreMapAnalyzer.BuildFromPlannedDecisions(_snapshot.Cpu, cmp);
        }
        else
        {
            mapSnap = CoreMapAnalyzer.BuildFromLiveDevices(_snapshot.Cpu, _snapshot.Devices);
            _liveCoreMap = mapSnap;
        }

        _coreMapControl.Width = Math.Max(_theme.Px(600), _coreMapScrollHost.ClientSize.Width - SystemInformation.VerticalScrollBarWidth - _theme.Px(6));
        _coreMapControl.BindSnapshot(mapSnap);
        _coreMapStatsLabel.Text =
            $"Pinned Cores: {mapSnap.PinnedCoreCount}/{mapSnap.Cells.Count}   •   " +
            $"Core 0: {mapSnap.Core0DeviceCount}   •   " +
            $"Collisions: {mapSnap.CollisionCoreCount}   •   Issues: {mapSnap.Issues.Count}";
        _coreMapStatsLabel.ForeColor = mapSnap.Issues.Any(i => i.Severity == CoreMapIssueSeverity.Critical)
            ? _theme.StatusCritical
            : mapSnap.Issues.Count > 0 ? _theme.StatusWarn : _theme.StatusOk;
    }

    private void RenderSelectedCoreDetails(CoreMapCellSummary? cell)
    {
        if (cell is null)
        {
            _coreMapInspectorBox.Text = "Click any CPU tile above to inspect physical core, SMT partner, CPPC rating, and assigned devices.";
            return;
        }

        var c = cell.Cpu;
        var sb = new StringBuilder();
        sb.AppendLine(CultureInfo.InvariantCulture, $"CPU {c.IndexInGroup} (Group {c.Group})  •  Physical Core #{c.PhysicalCoreId}  •  Tier: {c.Tier}  •  CCD {c.CcdIndex}  •  NUMA {c.NumaNode}");
        sb.AppendLine(CultureInfo.InvariantCulture, $"SMT Partner: {(c.SmtPartnerGlobalIndex.HasValue ? $"CPU {c.SmtPartnerGlobalIndex.Value} (Secondary={c.IsSmtSibling})" : "None")}  •  CPPC: Nominal={c.CppcNominalPerformance?.ToString(CultureInfo.InvariantCulture) ?? "N/A"}, Highest={c.CppcHighestPerformance?.ToString(CultureInfo.InvariantCulture) ?? "N/A"}");
        if (cell.Assignments.Count == 0)
        {
            sb.AppendLine("Assigned Devices: None (clean core ready for game threads).");
        }
        else
        {
            sb.AppendLine("Assigned Devices:");
            foreach (var a in cell.Assignments)
            {
                sb.AppendLine(CultureInfo.InvariantCulture, $"  • [{a.Category}] {a.FriendlyName} (Priority={a.Priority}, {(a.IsPlannedOverlay ? "Planned" : "Live")})");
            }
        }

        if (cell.HasAnyWarning)
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"Warnings: DirectCollision={cell.HasDirectCollision}, SmtSiblingCollision={cell.HasSmtSiblingCollision}, Core0={cell.IsCore0Warning}, VCacheCCD={cell.IsVCacheCcdContention}, LP-E={cell.IsLpELatencyWarning}");
        }

        _coreMapInspectorBox.Text = sb.ToString();
    }

    public void ExportVisualPreviewSnapshots(string outputDirectory)
    {
        Directory.CreateDirectory(outputDirectory);
        var snap = _scanner.Scan();
        LoadSnapshotIntoUi(snap);

        StartPosition = FormStartPosition.Manual;
        ShowInTaskbar = false;
        Location = new Point(-3000, -3000);
        Show();
        ApplyThemeAndLayout();
        Application.DoEvents();

        (int TabIdx, DeviceCategory? Filter, string FileName)[] views =
        [
            (0, null, "preview_devices.png"),
            (0, DeviceCategory.UsbXhci, "preview_devices_usb.png"),
            (1, null, "preview_coremap.png"),
            (2, null, "preview_xhci.png"),
            (4, null, "preview_network.png")
        ];

        foreach (var (tabIdx, filter, fileName) in views)
        {
            _activeCategoryFilter = filter;
            ApplyCardFilters();
            _tabStrip.SelectedIndex = tabIdx;
            SwitchActivePage(tabIdx);
            PerformLayout();
            Refresh();
            Application.DoEvents();

            using var bmp = new Bitmap(ClientSize.Width, ClientSize.Height);
            // Render each top-level child panel directly in Z-order so custom-painted child controls always appear even off-screen!
            using (var g = Graphics.FromImage(bmp))
            {
                g.Clear(_theme.BgRoot);
            }

            foreach (Control child in new Control[] { _headerPanel, _tabStrip, _pageDeck, _footerBar })
            {
                if (!child.Visible || child.Width <= 0 || child.Height <= 0) continue;
                using var childBmp = new Bitmap(child.Width, child.Height);
                child.DrawToBitmap(childBmp, new Rectangle(0, 0, child.Width, child.Height));
                using var g = Graphics.FromImage(bmp);
                g.DrawImageUnscaled(childBmp, child.Location);
            }

            bmp.Save(Path.Combine(outputDirectory, fileName), System.Drawing.Imaging.ImageFormat.Png);
        }

        Hide();
    }

    private static bool IsProcessElevated()
    {
        try
        {
            using var id = WindowsIdentity.GetCurrent();
            return new WindowsPrincipal(id).IsInRole(WindowsBuiltInRole.Administrator);
        }
        catch
        {
            return false;
        }
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            _hotplugDebounceTimer.Stop();
            _hotplugDebounceTimer.Dispose();
            _rawWorker?.Dispose();
            _theme.Dispose();
        }
        base.Dispose(disposing);
    }
}
