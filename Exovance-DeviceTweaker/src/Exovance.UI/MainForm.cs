using System.Globalization;
using System.Security.Principal;
using System.Text;
using Exovance.Core;
using Exovance.Diagnostics;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.RawInput;
using Exovance.Diagnostics.Xhci;
using Exovance.Optimization;
using Exovance.Recovery;
using Exovance.Windows;

namespace Exovance.UI;

public sealed partial class MainForm : Form
{
    private DpiTheme _theme;
    private ExovanceColorPalette _palette = ExovanceColorPalette.MidnightViolet;
    private UiLanguage _language = UiLanguage.Ru;
    private readonly IHardwareSystemScanner _scanner;
    private readonly IStateStore _stateStore;
    private readonly UnifiedOptimizationPlanner _planner = new();

    private HardwareSystemSnapshot? _snapshot;
    private bool _refreshing;
    private bool _rescanRequested;
    private bool _previewOpen;
    private bool _applyingLayout;
    private bool _needsRefresh;
    private UsbTopologySnapshot? _baselineUsb;
    private readonly bool _elevated = IsProcessElevated();
    private readonly Panel _empty = new();
    private string L(string ru, string en) => _language == UiLanguage.Ru ? ru : en;

    private CoreMapSnapshot? _liveCoreMap;
    private readonly HashSet<int> _stagedReservedCpus = new();
    private RawInputMonitorWorker? _rawWorker;
    private RawInputSnapshot? _lastCompletedRawSnapshot;
    private Exovance.Diagnostics.Irq.InterruptTraceResult? _lastCompletedTrace;
    private DeviceCategory? _activeCategoryFilter;
    private readonly System.Windows.Forms.Timer _hotplugDebounceTimer;
    private NativeUsbHotplugWatcher? _usbHotplugWatcher;
    private int _scanGeneration;

    private readonly List<DeviceCardControl> _deviceCards = new();
    private readonly List<XhciVisualCardControl> _xhciCards = new();

    // Custom-painted Obsidian Studio Header & Action Bar (ZERO classic white Win32 controls!)
    private DoubleBufferedPanel _headerPanel = null!;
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
    private DoubleBufferedPanel _filterBar = null!;
    private readonly List<(ExovanceButton Btn, DeviceCategory? Cat)> _filterButtons = new();
    private DoubleBufferedPanel _searchFrame = null!;
    private TextBox _searchBox = null!;
    private ExovanceDarkScrollPanel _devicesScrollHost = null!;

    // Core Map 2.0 + Embedded ReservedCpuSets Manager section
    private DoubleBufferedPanel _coreMapToolbar = null!;
    private ExovanceDropdown _coreMapModeSelector = null!;
    private ExovanceButton _btnCoreMapEtw = null!;
    private Label _coreMapStatsLabel = null!;
    private DoubleBufferedPanel _reservedBar = null!;
    private Label _reservedStatusLabel = null!;
    private ExovanceButton _btnReservedApply = null!;
    private ExovanceButton _btnReservedClear = null!;
    private ExovanceButton _btnReservedReset = null!;
    private ExovanceDarkScrollPanel _coreMapScrollHost = null!;
    private CoreMapControl _coreMapControl = null!;
    private TextBox _coreMapInspectorBox = null!;

    // xHCI Deep Inspector page
    private Label _xhciImodBanner = null!;
    private ExovanceDarkScrollPanel _xhciScrollHost = null!;

    // Raw Input & Network pages
    private DoubleBufferedPanel _rawTopPanel = null!;
    private ExovanceButton _btnToggleRaw = null!;
    private ExovanceDarkListView _rawListView = null!;
    private DoubleBufferedPanel _networkToolbar = null!;
    private ExovanceButton _btnRealtekDownloads = null!;
    private ExovanceButton _btnMsUpdateCatalog = null!;
    private Label _networkToolbarHint = null!;
    private ExovanceDarkListView _networkListView = null!;
    private TextBox _networkDetailsBox = null!;
    private IReadOnlyList<NetworkAdapterSnapshot> _displayedNetworks = Array.Empty<NetworkAdapterSnapshot>();
    private DoubleBufferedPanel _footerBar = null!;
    private string _footerText = string.Empty;

    private static Size FitScreen(Size requested, Size available) =>
        new(Math.Min(requested.Width, available.Width), Math.Min(requested.Height, available.Height));

    public MainForm(IHardwareSystemScanner? scanner = null, IStateStore? stateStore = null)
    {
        AutoScaleMode = AutoScaleMode.None;
        Icon = AppIcon.Instance;
        _theme = new DpiTheme(DeviceDpi);
        _scanner = scanner ?? new WindowsHardwareSystemScanner();
        _stateStore = stateStore ?? new WindowsLiveStateStore(() => WindowsCpuTopologyProvider.InspectTopology());

        _hotplugDebounceTimer = new System.Windows.Forms.Timer { Interval = 900 };
        _hotplugDebounceTimer.Tick += async (_, _) =>
        {
            _hotplugDebounceTimer.Stop();
            await RefreshHardwareAsync();
        };

        _usbHotplugWatcher = new NativeUsbHotplugWatcher(() =>
        {
            if (IsDisposed || Disposing || !IsHandleCreated) return;
            try
            {
                BeginInvoke(() =>
                {
                    if (IsDisposed || Disposing) return;
                    _hotplugDebounceTimer.Stop();
                    _hotplugDebounceTimer.Start();
                });
            }
            catch (InvalidOperationException) when (IsDisposed || Disposing || !IsHandleCreated) { }
        });

        Text = UiStrings.Get("AppTitle", _language);
        MinimumSize = new Size(_theme.Px(740), _theme.Px(480));
        Size = FitScreen(new Size(_theme.Px(1240), _theme.Px(900)), Screen.FromPoint(Cursor.Position).WorkingArea.Size);
        StartPosition = FormStartPosition.CenterScreen;
        BackColor = _theme.BgRoot;
        ForeColor = _theme.TextPrimary;
        KeyPreview = true;

        BuildShell();
        ActiveControl = _tabStrip;
        SetEditingEnabled(false);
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
        _headerPanel = new DoubleBufferedPanel { Dock = DockStyle.Top };
        _headerPanel.Paint += PaintStudioHeader;

        _profileSelector = new ExovanceDropdown(_theme);

        _btnApplyPending = new ExovanceButton(_theme, "APPLY", ExovanceButtonVariant.PrimaryAccent) { Enabled = false };
        _btnApplyPending.Click += (_, _) => PreviewAndApplyManualEdits();

        _btnAutoPreview = new ExovanceButton(_theme, "AUTO OPTIMIZATION", ExovanceButtonVariant.PrimaryAccent);
        _btnAutoPreview.Click += (_, _) => ShowAutoPlanPreview();

        _diagnostics = new ExovanceButton(_theme, "Diagnostics");
        _diagnostics.Click += (_, _) => ShowDiagnostics();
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

        _btnTheme = new ExovanceButton(_theme, "Theme");
        _btnTheme.Click += (_, _) => TogglePalette();

        _btnLang = new ExovanceButton(_theme, "RU / EN");
        _btnLang.Click += (_, _) =>
        {
            _language = _language == UiLanguage.Ru ? UiLanguage.En : UiLanguage.Ru;
            ApplyLocalizedText();
            ApplyThemeAndLayout();
        };

        _headerPanel.Controls.AddRange([
            _profileSelector, _btnApplyPending, _btnAutoPreview, _btnAudit, _diagnostics,
            _btnBackup, _btnRestore, _btnReset, _btnExport, _btnRefresh, _btnTheme, _btnLang
        ]);

        // 2. Dark Segmented Tab Bar + Page Deck
        _tabStrip = new ExovanceTabStrip(_theme) { Dock = DockStyle.Top, TabIndex = 0 };
        _tabStrip.SelectedIndexChanged += (_, idx) => SwitchActivePage(idx);

        _pageDeck = new Panel { Dock = DockStyle.Fill, BackColor = _theme.BgRoot };
        _pageDevices = new Panel { Dock = DockStyle.Fill, Visible = true };
        _pageCoreMap = new Panel { Dock = DockStyle.Fill, Visible = false };
        _pageXhci = new Panel { Dock = DockStyle.Fill, Visible = false };
        _pageRawInput = new Panel { Dock = DockStyle.Fill, Visible = false };
        _pageNetwork = new Panel { Dock = DockStyle.Fill, Visible = false };

        // Page 0: Devices & IRQ Cards
        _filterBar = new DoubleBufferedPanel { Dock = DockStyle.Top };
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
                ChipAccent = cat is { } category ? DpiTheme.DeviceAccent(category) : null,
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

        _searchFrame = new DoubleBufferedPanel();
        _searchFrame.Paint += (_, pe) =>
        {
            pe.Graphics.Clear(_theme.BgRoot);
            DpiTheme.FillAndDrawRounded(pe.Graphics, new Rectangle(0, 0, _searchFrame.Width - 1, _searchFrame.Height - 1),
                _theme.Px(7), _theme.BgControl, _theme.BorderSubtle, 1f);
            Symbols.Draw(pe.Graphics, Symbol.Search, new Rectangle(_theme.Px(10), _theme.Px(8), _theme.Px(16), _theme.Px(16)), _theme.TextSecondary);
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
        _devicesScrollHost.ClientSizeChanged += (_, _) => LayoutDeviceCards();
        _empty.Dock = DockStyle.Fill;
        _empty.Paint += (_, e) =>
        {
            e.Graphics.Clear(_theme.BgRoot);
            string message = _refreshing ? UiStrings.Get("StatusScanning", _language)
                : _snapshot is null || _snapshot.Devices.Count == 0
                    ? L("Устройства не обнаружены. Обновите список (F5).", "No devices found. Refresh with F5.")
                    : L("Нет совпадений. Измените фильтр или запрос.", "No matches. Change the filter or search.");
            TextRenderer.DrawText(e.Graphics, message, _theme.FontBody, _empty.ClientRectangle,
                _theme.TextSecondary, TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
        };
        _devicesScrollHost.Controls.Add(_empty);
        _pageDevices.Controls.Add(_devicesScrollHost);
        _pageDevices.Controls.Add(_filterBar);

        // Page 1: Interactive Core Map 2.0 + ReservedCpuSets Manager
        _coreMapToolbar = new DoubleBufferedPanel { Dock = DockStyle.Top };
        _coreMapModeSelector = new ExovanceDropdown(_theme);
        _coreMapModeSelector.SelectedIndexChanged += (_, _) => RenderCoreMap();
        _btnCoreMapEtw = new ExovanceButton(_theme, "ISR / DPC · 10 s");
        _btnCoreMapEtw.Click += (_, _) => ShowDiagnostics();
        _coreMapStatsLabel = new Label { AutoSize = false, UseMnemonic = false, AutoEllipsis = true, TextAlign = ContentAlignment.MiddleLeft };
        _coreMapToolbar.Controls.AddRange([_coreMapModeSelector, _btnCoreMapEtw, _coreMapStatsLabel]);

        _reservedBar = new DoubleBufferedPanel { Dock = DockStyle.Top, Visible = false };
        _reservedStatusLabel = new Label { AutoSize = false, UseMnemonic = false, AutoEllipsis = true, TextAlign = ContentAlignment.MiddleLeft };
        _btnReservedApply = new ExovanceButton(_theme, "Preview & Apply", ExovanceButtonVariant.PrimaryAccent);
        _btnReservedApply.Click += (_, _) => PreviewAndApplyReservedCpuSets();
        _btnReservedClear = new ExovanceButton(_theme, "Clear", ExovanceButtonVariant.Warning);
        _btnReservedClear.Click += (_, _) => PreviewAndClearReservedCpuSets();
        _btnReservedReset = new ExovanceButton(_theme, "Reset Selection");
        _btnReservedReset.Click += (_, _) => ResetStagedReservedCpuSets();
        _reservedBar.Controls.AddRange([_reservedStatusLabel, _btnReservedApply, _btnReservedClear, _btnReservedReset]);

        _coreMapInspectorBox = CreateDarkInspectorBox();
        _coreMapInspectorBox.Dock = DockStyle.Bottom;

        _coreMapScrollHost = new ExovanceDarkScrollPanel { Dock = DockStyle.Fill };
        _coreMapControl = new CoreMapControl(_theme) { Dock = DockStyle.Top };
        _coreMapControl.SelectedCellChanged += (_, cell) => RenderSelectedCoreDetails(cell);
        _coreMapControl.ReservedCpuToggled += (_, cpuIdx) => ToggleStagedReservedCpu(cpuIdx);
        _coreMapScrollHost.Controls.Add(_coreMapControl);
        _coreMapScrollHost.Resize += (_, _) => _coreMapControl.RecalculateLayout();

        _pageCoreMap.Controls.Add(_coreMapScrollHost);
        _pageCoreMap.Controls.Add(_coreMapInspectorBox);
        _pageCoreMap.Controls.Add(_reservedBar);
        _pageCoreMap.Controls.Add(_coreMapToolbar);

        // Page 2: Deep xHCI Inspector
        _xhciImodBanner = new Label
        {
            Dock = DockStyle.Top,
            UseMnemonic = false,
            TextAlign = ContentAlignment.MiddleLeft,
            Text = "    " + XhciDiagnosticsAnalyzer.ImodUserModeHonestNote
        };
        _xhciScrollHost = new ExovanceDarkScrollPanel { Dock = DockStyle.Fill };
        _xhciScrollHost.ClientSizeChanged += (_, _) => LayoutXhciCards();
        _pageXhci.Controls.Add(_xhciScrollHost);
        _pageXhci.Controls.Add(_xhciImodBanner);

        // Page 3: Raw Input Worker (structured ExovanceDarkListView!)
        _rawTopPanel = new DoubleBufferedPanel { Dock = DockStyle.Top };
        _btnToggleRaw = new ExovanceButton(_theme, "START RAW INPUT", ExovanceButtonVariant.PrimaryAccent);
        _rawTopPanel.Paint += (_, e) =>
        {
            var r = new Rectangle(_btnToggleRaw.Right + _theme.Px(16), 0,
                Math.Max(1, _rawTopPanel.Width - _btnToggleRaw.Right - _theme.Px(32)), _rawTopPanel.Height);
            TextRenderer.DrawText(e.Graphics, L("Двигайте мышь. Интервалы оценены по пакетам Windows.", "Move the mouse. Intervals are estimated from Windows batches."),
                _theme.FontSmall, r, _theme.TextSecondary, TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine | TextFormatFlags.EndEllipsis);
        };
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

        // Page 4: Network & Driver Awareness (structured ExovanceDarkListView + Driver/RSS Inspector + Official Links!)
        _networkToolbar = new DoubleBufferedPanel { Dock = DockStyle.Top };
        _btnRealtekDownloads = new ExovanceButton(_theme, "Realtek Download Center");
        _btnRealtekDownloads.Click += (_, _) => OpenOfficialUrl("https://www.realtek.com/Download/List?cate_id=584");
        _btnMsUpdateCatalog = new ExovanceButton(_theme, "Microsoft Update Catalog");
        _btnMsUpdateCatalog.Click += (_, _) =>
        {
            int index = Math.Max(0, _networkListView.SelectedIndex);
            if (index >= _displayedNetworks.Count) return;
            var selected = _displayedNetworks[index];
            if (selected.IsVirtual || !SafetyValidators.ValidatePciInstanceId(selected.InstanceId).IsValid) return;
            // Only VEN/DEV go to the catalog, never the unique instance suffix.
            string hardwareId = selected.InstanceId[..21];
            OpenOfficialUrl("https://www.catalog.update.microsoft.com/Search.aspx?q=" + Uri.EscapeDataString(hardwareId));
        };
        _networkToolbarHint = new Label { AutoSize = false, UseMnemonic = false, TextAlign = ContentAlignment.MiddleLeft };
        _networkToolbar.Controls.AddRange([_btnRealtekDownloads, _btnMsUpdateCatalog, _networkToolbarHint]);

        _networkListView = new ExovanceDarkListView(_theme) { Dock = DockStyle.Fill };
        _networkListView.Columns.Add("MODEL", 115);
        _networkListView.Columns.Add("ADAPTER", 250);
        _networkListView.Columns.Add("DRIVER (.SYS / INF / SIG)", 230);
        _networkListView.Columns.Add("REGISTRY RSS", 215);
        _networkListView.Columns.Add("LIVE CIM RSS", 225);
        _networkListView.Columns.Add("DRIFT / DIAGNOSTICS", 260);
        _networkListView.SelectedIndexChanged += (_, _) => RenderSelectedNetworkDetails();

        _networkDetailsBox = CreateDarkInspectorBox();
        _networkDetailsBox.Dock = DockStyle.Bottom;
        _networkDetailsBox.WordWrap = true;

        _pageNetwork.Controls.Add(_networkListView);
        _pageNetwork.Controls.Add(_networkDetailsBox);
        _pageNetwork.Controls.Add(_networkToolbar);

        _pageDeck.Controls.AddRange([_pageDevices, _pageCoreMap, _pageXhci, _pageRawInput, _pageNetwork]);

        _footerBar = new DoubleBufferedPanel { Dock = DockStyle.Bottom };
        _footerBar.Paint += (_, pe) =>
        {
            pe.Graphics.Clear(_theme.BgSurface);
            pe.Graphics.DrawLine(_theme.PenBorder, 0, 0, _footerBar.Width, 0);
            var r = new Rectangle(_theme.Px(16), 0, Math.Max(40, _footerBar.Width - _theme.Px(32)), _footerBar.Height);
            string status = HasPendingReservation
                ? L("Карта ядер · Примените или отмените выбор CPU.    ", "Core map · Apply or discard your CPU selection.    ")
                : _history.Length > 0 && _snapshot is not null && !_refreshing && !_needsRefresh &&
                !_deviceCards.Any(c => c.HasPendingChanges) ? _lastStatus + "     /     " : "";
            TextRenderer.DrawText(pe.Graphics, status + _footerText, _theme.FontSmall, r, PendingRestart ? _theme.StatusWarn : _theme.TextSecondary,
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
        if (index == 0) LayoutDeviceCards();
        if (index == 2 && _snapshot is not null) RebuildXhciCards(_snapshot);
    }

    private void ApplyLocalizedText()
    {
        Text = UiStrings.Get("AppTitle", _language);
        _diagnostics.Text = L("Диагностика", "Diagnostics");
        _hints.SetToolTip(_diagnostics, L("История, проверка после перезагрузки, сравнение TXT, замер ISR/DPC", "History, restart verification, TXT comparison and ISR/DPC capture"));
        _hints.SetToolTip(_profileSelector, L("Standard разделяет устройства. Compact объединяет периферию. Competitive — эксперимент.", "Standard spreads devices. Compact groups I/O. Competitive is experimental."));
        _hints.SetToolTip(_btnReset, L("Удаляет переопределения IRQ и лимиты MSI всех подходящих устройств. Сначала проверьте список.", "Removes IRQ overrides and MSI limits across eligible devices. Review first."));
        _hints.SetToolTip(_btnApplyPending, L("Открыть список ручных правок", "Review manual edits"));
        _btnTheme.Text = L("Тема", "Theme");
        _btnLang.Text = L("EN", "RU");
        string[] labels = [L("Все", "All"), "GPU", "USB", L("Сеть", "Network"), L("Аудио", "Audio"), L("Диски", "Storage")];
        for (int i = 0; i < _filterButtons.Count; i++) _filterButtons[i].Btn.Text = labels[i];
        foreach (var card in _deviceCards) card.SetLanguage(_language);
        foreach (var xcard in _xhciCards) xcard.SetLanguage(_language);
        if (_networkListView is not null && _networkListView.Columns.Count >= 6)
        {
            _networkListView.Columns[0].Text = L("МОДЕЛЬ", "MODEL");
            _networkListView.Columns[1].Text = L("АДАПТЕР", "ADAPTER");
            _networkListView.Columns[2].Text = L("ДРАЙВЕР (.SYS / INF / ПОДПИСЬ)", "DRIVER (.SYS / INF / SIG)");
            _networkListView.Columns[3].Text = L("RSS (РЕЕСТР)", "REGISTRY RSS");
            _networkListView.Columns[4].Text = L("RSS (LIVE CIM)", "LIVE CIM RSS");
            _networkListView.Columns[5].Text = L("ДИАГНОСТИКА / РАСХОЖДЕНИЯ", "DRIFT / DIAGNOSTICS");
            if (_snapshot is not null) RenderNetworkInspector(_snapshot);
        }
        _empty.Invalidate();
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

        int prevModeIdx = Math.Max(0, _coreMapModeSelector.SelectedIndex);
        _coreMapModeSelector.SetItems([
            L("Текущие IRQ (Current)", "Current IRQ Layout"),
            L("Предпросмотр: Standard", "Standard Preview"),
            L("Предпросмотр: Compact", "Compact Preview"),
            L("Предпросмотр: Competitive · β", "Competitive Preview"),
            L("Зарезервированные CPU (ReservedCpuSets)", "Reserved CPU Sets"),
            L("Распределение DPC (ETW)", "DPC Distribution"),
            L("Распределение ISR (ETW)", "ISR Distribution"),
            L("Совмещённый вид (Combined)", "Combined View")
        ], prevModeIdx);
        _btnCoreMapEtw.Text = L("Замер ISR/DPC (10 с)", "ISR / DPC · 10 s");
        _btnReservedApply.Text = L("Предпросмотр и запись", "Preview & Apply");
        _btnReservedClear.Text = L("Очистить резерв", "Clear Reserved");
        _btnReservedReset.Text = L("Сбросить выбор", "Reset Selection");
        _hints.SetToolTip(_btnReservedApply, L("Экспериментально: записать ReservedCpuSets через PlanDiff с автобэкапом (требуется перезагрузка).", "Experimental: write ReservedCpuSets via PlanDiff with auto-backup (restart required)."));
        _hints.SetToolTip(_btnReservedClear, L("Удалить параметр реестра ReservedCpuSets (требуется перезагрузка).", "Delete the ReservedCpuSets registry value (restart required)."));
        _coreMapControl.SetLanguage(_language);

        int prevIdx = Math.Max(0, _profileSelector.SelectedIndex);
        _profileSelector.SetItems([
            UiStrings.Get("ProfileStandard", _language),
            UiStrings.Get("ProfileCompact", _language),
            "Competitive · β"
        ], prevIdx);

        if (!_refreshing && !_needsRefresh) UpdateSummary();
        if (_snapshot is not null) RenderCoreMap();
        _headerPanel.Invalidate();
    }

    private void PaintStudioHeader(object? sender, PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgSurface);

        int P(int n) => _theme.Px(n);
        int x = _theme.MarginX(_headerPanel.Width);
        const TextFormatFlags line = TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine |
            TextFormatFlags.NoPrefix | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPadding;
        Symbols.Draw(g, Symbol.Brand, new Rectangle(x, P(16), P(32), P(32)), _theme.AccentPrimary);
        TextRenderer.DrawText(g, "Exovance", _theme.FontHero, new Rectangle(x + P(43), 0, P(122), P(64)), _theme.TextPrimary, line);
        int cpuX = x + P(164);
        g.DrawLine(_theme.PenBorder, cpuX - P(14), P(17), cpuX - P(14), P(47));
        int right = _btnTheme.Left - P(15);
        string access = UiStrings.Get(_elevated ? "AdminBadge" : "ReadOnlyBadge", _language);
        int accessW = TextRenderer.MeasureText(access, _theme.FontSmall).Width + P(16);
        if (right - accessW > cpuX + P(245))
        {
            right -= accessW;
            using var brush = new SolidBrush(_elevated ? _theme.StatusOk : _theme.StatusWarn);
            g.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
            g.FillEllipse(brush, right, P(29), P(7), P(7));
            TextRenderer.DrawText(g, access, _theme.FontSmall, new Rectangle(right + P(14), 0, accessW, P(64)), _theme.TextSecondary, line);
            right -= P(16);
        }
        var cpu = _snapshot?.Cpu;
        string processor = cpu is null ? "Device Tweaker" : $"{cpu.BrandName}   {cpu.TotalPhysicalCores}C / {cpu.TotalLogicalCount}T";
        string details = cpu is null ? "Device Tweaker 0.0.4" :
            $"SMT {(cpu.HasSmt ? L("вкл.", "On") : L("выкл.", "Off"))}    ·    {(cpu.IsHybrid ? "Hybrid    ·    " : "")}" +
            $"{L("На CPU 0", "On CPU 0")}  {_liveCoreMap?.Core0DeviceCount}    ·    {L("Общие ядра", "Shared cores")}  {_liveCoreMap?.CollisionCoreCount}";
        int w = Math.Max(1, right - cpuX);
        if (w < P(360) && cpu is not null) details = $"SMT {(cpu.HasSmt ? L("вкл.", "On") : L("выкл.", "Off"))}    ·    Core 0  {_liveCoreMap?.Core0DeviceCount}";
        TextRenderer.DrawText(g, processor, _theme.FontBodyBold, new Rectangle(cpuX, P(11), w, P(21)), _theme.TextPrimary, line);
        TextRenderer.DrawText(g, details, _theme.FontSmall, new Rectangle(cpuX, P(32), w, P(21)), _theme.TextMuted, line);
    }

    private void PaintFilterBarHud(object? sender, PaintEventArgs e) => e.Graphics.Clear(_theme.BgRoot);

    internal void TogglePalette()
    {
        _palette = _palette == ExovanceColorPalette.MidnightViolet
            ? ExovanceColorPalette.MidnightBlue
            : ExovanceColorPalette.MidnightViolet;
        ReplaceTheme(DeviceDpi);
    }

    private void ReplaceTheme(int dpi)
    {
        var old = _theme;
        _theme = new DpiTheme(dpi, _palette);
        ApplyThemeAndLayout();
        old.Dispose();
    }

    // Control.Font ignores value-equal assignments. Remove the old reference
    // before retiring its theme, even if the new font has identical metrics.
    private static void BindFont(Control control, Font font)
    {
        if (ReferenceEquals(control.Font, font)) return;
        control.ResetFont();
        control.Font = font;
    }

    private void ApplyThemeAndLayout()
    {
        if (_applyingLayout || _footerBar is null) return;
        _applyingLayout = true;
        SuspendLayout();
        try
        {
            BackColor = _theme.BgRoot;
            ForeColor = _theme.TextPrimary;
            _pageDeck.BackColor = _theme.BgRoot;
            _headerPanel.BackColor = _theme.BgSurface;
            _filterBar.BackColor = _theme.BgRoot;
            int P(int n) => _theme.Px(n);
            int pad = _theme.MarginX(ClientSize.Width);
            int right = ClientSize.Width - pad;
            int gap = P(8);
            int btnH = P(34);
            int x = right;
            foreach (var btn in new[] { _btnLang, _btnTheme })
            {
                btn.UpdateTheme(_theme);
                int w = btn == _btnLang ? P(48) : P(76);
                btn.SetBounds(x - w, P(16), w, P(32));
                x -= w + gap;
            }
            int y = P(66);
            _profileSelector.UpdateTheme(_theme);
            _profileSelector.SetBounds(pad, y, P(158), btnH);
            x = _profileSelector.Right + gap;
            foreach (var btn in new[] { _btnAutoPreview, _btnApplyPending, _btnAudit, _diagnostics, _btnBackup, _btnRestore, _btnReset, _btnExport, _btnRefresh })
            {
                btn.UpdateTheme(_theme);
                string label = btn == _btnApplyPending ? UiStrings.Get("BtnApply", _language) + " (99)" : btn.Text;
                int width = Math.Max(P(58), TextRenderer.MeasureText(label, _theme.FontBodyBold).Width + P(16));
                if (x + width > right)
                {
                    x = pad;
                    y += btnH + gap;
                }
                if (btn == _btnRefresh) x = right - width;
                btn.SetBounds(x, y, width, btnH);
                x += width + gap;
            }
            _headerPanel.Height = y + btnH + P(6);
            _headerPanel.Invalidate();
            _tabStrip.Height = P(46);
            _tabStrip.UpdateTheme(_theme);

            int fx = pad;
            foreach (var (b, cat) in _filterButtons)
            {
                b.UpdateTheme(_theme);
                b.IsActiveChip = _activeCategoryFilter == cat;
                int bw = Math.Max(P(54), TextRenderer.MeasureText(b.Text, _theme.FontSmall).Width + P(18));
                b.SetBounds(fx, P(14), bw, P(30));
                fx += bw + P(4);
            }
            BindFont(_searchBox, _theme.FontBody);
            _searchBox.BackColor = _theme.BgControl;
            _searchBox.ForeColor = _theme.TextPrimary;
            bool wrap = right - fx < P(216);
            int searchW = Math.Min(P(310), right - (wrap ? pad : fx));
            searchW = Math.Max(P(160), searchW);
            _filterBar.Height = P(wrap ? 96 : 58);
            _searchFrame.SetBounds(wrap ? pad : right - searchW, P(wrap ? 54 : 13), searchW, P(32));
            _searchBox.SetBounds(P(32), (P(32) - _searchBox.PreferredHeight) / 2, searchW - P(40), _searchBox.PreferredHeight);
            _searchFrame.Invalidate();
            _filterBar.Invalidate();
            _devicesScrollHost.BackColor = _theme.BgRoot;
            _xhciScrollHost.BackColor = _theme.BgRoot;

            // Core Map 2.0 + ReservedCpuSets bar
            _coreMapToolbar.BackColor = _theme.BgSurface;
            _coreMapToolbar.Height = _theme.Px(46);
            _coreMapModeSelector.UpdateTheme(_theme);
            _coreMapModeSelector.SetBounds(_theme.Px(16), _theme.Px(8), _theme.Px(290), _theme.Px(30));
            _btnCoreMapEtw.UpdateTheme(_theme);
            int etwW = Math.Max(_theme.Px(120), TextRenderer.MeasureText(_btnCoreMapEtw.Text, _theme.FontBodyBold).Width + _theme.Px(20));
            _btnCoreMapEtw.SetBounds(_coreMapModeSelector.Right + _theme.Px(10), _theme.Px(8), etwW, _theme.Px(30));
            BindFont(_coreMapStatsLabel, _theme.FontBodyBold);
            _coreMapStatsLabel.SetBounds(
                _btnCoreMapEtw.Right + _theme.Px(14),
                _theme.Px(8),
                Math.Max(_theme.Px(120), ClientSize.Width - _btnCoreMapEtw.Right - _theme.Px(28)),
                _theme.Px(30));

            _reservedBar.BackColor = _theme.BgInset;
            _reservedBar.Height = _theme.Px(46);
            _btnReservedApply.UpdateTheme(_theme);
            _btnReservedClear.UpdateTheme(_theme);
            _btnReservedReset.UpdateTheme(_theme);
            int rApplyW = Math.Max(_theme.Px(140), TextRenderer.MeasureText(_btnReservedApply.Text, _theme.FontBodyBold).Width + _theme.Px(20));
            int rClearW = Math.Max(_theme.Px(110), TextRenderer.MeasureText(_btnReservedClear.Text, _theme.FontBodyBold).Width + _theme.Px(18));
            int rResetW = Math.Max(_theme.Px(110), TextRenderer.MeasureText(_btnReservedReset.Text, _theme.FontBodyBold).Width + _theme.Px(18));
            int rx = Math.Max(_theme.Px(220), ClientSize.Width - _theme.Px(16));
            _btnReservedReset.SetBounds(rx - rResetW, _theme.Px(8), rResetW, _theme.Px(30));
            rx = _btnReservedReset.Left - _theme.Px(8);
            _btnReservedClear.SetBounds(rx - rClearW, _theme.Px(8), rClearW, _theme.Px(30));
            rx = _btnReservedClear.Left - _theme.Px(8);
            _btnReservedApply.SetBounds(rx - rApplyW, _theme.Px(8), rApplyW, _theme.Px(30));
            BindFont(_reservedStatusLabel, _theme.FontSmall);
            _reservedStatusLabel.SetBounds(
                _theme.Px(16),
                _theme.Px(6),
                Math.Max(_theme.Px(160), _btnReservedApply.Left - _theme.Px(28)),
                _theme.Px(34));

            BindFont(_coreMapInspectorBox, _theme.FontMono);
            _coreMapInspectorBox.BackColor = _theme.BgInset;
            _coreMapInspectorBox.ForeColor = _theme.TextPrimary;
            _coreMapInspectorBox.Height = _theme.Px(156);
            _coreMapScrollHost.BackColor = _theme.BgRoot;
            _coreMapControl.UpdateTheme(_theme);

            // xHCI banner
            BindFont(_xhciImodBanner, _theme.FontSmall);
            _xhciImodBanner.BackColor = _theme.BgInset;
            _xhciImodBanner.ForeColor = _theme.AccentPrimary;
            _xhciImodBanner.Height = _theme.Px(30);

            // Raw Input & Network ListViews
            _rawTopPanel.BackColor = _theme.BgRoot;
            _rawTopPanel.Invalidate();
            _rawTopPanel.Height = _theme.Px(48);
            _btnToggleRaw.UpdateTheme(_theme);
            _btnToggleRaw.SetBounds(_theme.Px(16), _theme.Px(9), _theme.Px(185), _theme.Px(30));
            _rawListView.UpdateTheme(_theme);
            _networkToolbar.BackColor = _theme.BgSurface;
            _networkToolbar.Height = _theme.Px(46);
            _btnRealtekDownloads.UpdateTheme(_theme);
            _btnMsUpdateCatalog.UpdateTheme(_theme);
            int rtkW = Math.Max(_theme.Px(165), TextRenderer.MeasureText(_btnRealtekDownloads.Text, _theme.FontBodyBold).Width + _theme.Px(20));
            int catW = Math.Max(_theme.Px(190), TextRenderer.MeasureText(_btnMsUpdateCatalog.Text, _theme.FontBodyBold).Width + _theme.Px(20));
            _btnRealtekDownloads.SetBounds(_theme.Px(16), _theme.Px(8), rtkW, _theme.Px(30));
            _btnMsUpdateCatalog.SetBounds(_btnRealtekDownloads.Right + _theme.Px(8), _theme.Px(8), catW, _theme.Px(30));
            BindFont(_networkToolbarHint, _theme.FontSmall);
            _networkToolbarHint.ForeColor = _theme.TextSecondary;
            _networkToolbarHint.SetBounds(
                _btnMsUpdateCatalog.Right + _theme.Px(12),
                _theme.Px(8),
                Math.Max(_theme.Px(120), ClientSize.Width - _btnMsUpdateCatalog.Right - _theme.Px(24)),
                _theme.Px(30));
            _networkListView.UpdateTheme(_theme);
            BindFont(_networkDetailsBox, _theme.FontMono);
            _networkDetailsBox.BackColor = _theme.BgInset;
            _networkDetailsBox.ForeColor = _theme.TextPrimary;
            _networkDetailsBox.Height = _theme.Px(164);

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
            _applyingLayout = false;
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
        ReplaceTheme(e.DeviceDpiNew);
        MinimumSize = FitScreen(new Size(_theme.Px(740), _theme.Px(480)), Screen.FromControl(this).WorkingArea.Size);
        if (!_refreshing && !_needsRefresh) UpdateSummary();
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
        if (e.Control && e.KeyCode == Keys.F)
        {
            _tabStrip.SelectedIndex = 0;
            _searchBox.Focus();
            _searchBox.SelectAll();
            e.SuppressKeyPress = true;
        }
        if (e.KeyCode == Keys.F5)
        {
            _ = RefreshHardwareAsync();
            e.Handled = true;
        }
    }

    internal bool HasPendingReservation => _snapshot?.ReservedCpuSets is { IsSupported: true } current &&
        !_stagedReservedCpus.SetEquals(current.LogicalProcessors);

    private bool CanEditReservation => !_refreshing && !_needsRefresh && !_previewOpen &&
        _snapshot?.ReservedCpuSets is { IsSupported: true } && !_deviceCards.Any(c => c.HasPendingChanges);

    public async Task RefreshHardwareAsync()
    {
        if (IsDisposed || Disposing) return;
        if (_refreshing || _previewOpen)
        {
            _rescanRequested = true;
            return;
        }
        if (!_needsRefresh && (HasPendingReservation || _deviceCards.Any(c => c.HasPendingChanges)))
        {
            _footerText = L("Обновление отложено. Примените или отмените правки.", "Refresh paused. Apply or revert your edits.");
            _footerBar.Invalidate();
            return;
        }
        _refreshing = true;
        _footerText = UiStrings.Get("StatusScanning", _language);
        _footerBar.Invalidate();
        _empty.Invalidate();
        _btnRefresh.Enabled = false;
        SetEditingEnabled(false);
        try
        {
            do
            {
                _rescanRequested = false;
                int gen = Interlocked.Increment(ref _scanGeneration);
                var snap = await Task.Run(() => _scanner.Scan());
                if (IsDisposed || Disposing) return;
                if (gen != Volatile.Read(ref _scanGeneration)) continue;
                if (!_rescanRequested)
                {
                    LoadSnapshotIntoUi(snap);
                    _needsRefresh = false;
                }
            } while (_rescanRequested);
        }
        catch (Exception ex) when (ex is not OutOfMemoryException)
        {
            if (IsDisposed || Disposing) return;
            _needsRefresh = true;
            _footerText = L("Сканирование не удалось. F5 для повтора. ", "Scan failed. Press F5 to retry. ") + ex.Message;
            _footerBar.Invalidate();
        }
        finally
        {
            _refreshing = false;
            if (!IsDisposed && !Disposing)
            {
                _btnRefresh.Enabled = true;
                _empty.Invalidate();
                SetEditingEnabled(!_needsRefresh);
            }
        }
    }

    private void SetEditingEnabled(bool enabled)
    {
        _devicesScrollHost.Enabled = enabled;
        _coreMapControl.Enabled = enabled;
        _reservedBar.Enabled = enabled;
        _diagnostics.Enabled = _btnAudit.Enabled = _btnExport.Enabled = _btnBackup.Enabled = _btnToggleRaw.Enabled = enabled;
        UpdatePendingApplyButtonText();
        if (enabled && _snapshot is not null) RenderCoreMap();
    }

    public void LoadSnapshotIntoUi(HardwareSystemSnapshot snap)
    {
        ArgumentNullException.ThrowIfNull(snap);
        if (_rawWorker is not null) StopRawInput();
        _snapshot = snap;
        _lastTrace = null; // Never overlay an old capture on a new hardware snapshot.
        _stagedReservedCpus.Clear();
        if (snap.ReservedCpuSets is { LogicalProcessors: { Count: > 0 } existingReserved })
        {
            foreach (int idx in existingReserved) _stagedReservedCpus.Add(idx);
        }
        _lastStatus = LastStatus();
        _baselineUsb = snap.Usb;
        _liveCoreMap = CurrentLayout(snap);

        ApplyLocalizedText();
        RebuildDeviceCards(snap);
        RenderCoreMap();
        RebuildXhciCards(snap);
        RenderNetworkInspector(snap);
        _headerPanel.Invalidate();

        if (!_refreshing) SetEditingEnabled(true);
        UpdateSummary();
    }

    private void UpdateSummary()
    {
        if (_snapshot is not { } snap)
        {
            _footerText = UiStrings.Get("StatusReady", _language);
            _footerBar.Invalidate();
            return;
        }
        _footerText = L($"Устройств  {snap.Devices.Count}     /     USB-контроллеров  {snap.Usb.Controllers.Count}     /     Физических адаптеров  {snap.NetworkAdapters.Count(n => !n.IsVirtual)}",
            $"Devices  {snap.Devices.Count}     /     USB controllers  {snap.Usb.Controllers.Count}     /     Physical adapters  {snap.NetworkAdapters.Count(n => !n.IsVirtual)}")
            + $"      ·      {(_elevated ? UiStrings.Get("AdminBadge", _language) : UiStrings.Get("ReadOnlyBadge", _language))}     ·     {DeviceDpi * 100 / 96}%";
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
                var card = new DeviceCardControl(_theme, dev, snap.Cpu.Group0Cpus, snap.Cpu.IsMultiGroup || snap.Cpu.TopologySource == "Environment.ProcessorCount fallback");
                card.SetLanguage(_language);
                card.PendingStateChanged += (_, _) =>
                {
                    UpdatePendingApplyButtonText();
                    if (SelectedCoreMapMode == CoreMapViewMode.ReservedCpuSets) RenderCoreMap();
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
        bool any = false;
        foreach (var card in _deviceCards)
        {
            bool catOk = !_activeCategoryFilter.HasValue || card.Device.Category == _activeCategoryFilter.Value;
            bool textOk = string.IsNullOrEmpty(q) ||
                          card.Device.FriendlyName.Contains(q, StringComparison.OrdinalIgnoreCase) ||
                          card.Device.InstanceId.Contains(q, StringComparison.OrdinalIgnoreCase);
            card.MatchesFilter = catOk && textOk;
            card.Visible = card.MatchesFilter;
            any |= card.MatchesFilter;
        }
        _empty.Visible = !any;
        _empty.Invalidate();

        LayoutDeviceCards();
    }

    private void LayoutDeviceCards()
    {
        int pad = _theme.MarginX(ClientSize.Width);
        int hostWidth = _devicesScrollHost.ClientSize.Width;
        int availW = Math.Max(_theme.Px(600), hostWidth - (pad * 2));
        int cardW = Math.Min(_theme.Px(1220), availW);
        int cardX = Math.Max(pad, (_devicesScrollHost.ClientSize.Width - cardW) / 2);

        // Always position from logical content coordinates and the current scroll offset.
        int scrollOffset = _devicesScrollHost.AutoScrollPosition.Y;
        int logicalY = 0;

        _devicesScrollHost.SuspendLayout();
        try
        {
            foreach (var card in _deviceCards)
            {
                if (!card.MatchesFilter) continue;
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
            _devicesScrollHost.ResumeLayout(performLayout: true);
            // WinForms can keep the virtual width from before a resize when only Y changed.
            if (_devicesScrollHost.DisplayRectangle.Width > _devicesScrollHost.ClientSize.Width)
                _devicesScrollHost.PerformLayout();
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
                var card = new XhciVisualCardControl(_theme, ctrl, _language);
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
        int pad = _theme.MarginX(ClientSize.Width);
        int availW = Math.Max(_theme.Px(600), _xhciScrollHost.ClientSize.Width - (pad * 2));
        int cardW = Math.Min(_theme.Px(1220), availW);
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
            _xhciScrollHost.ResumeLayout(performLayout: true);
            // WinForms can keep the virtual width from before a resize when only Y changed.
            if (_xhciScrollHost.DisplayRectangle.Width > _xhciScrollHost.ClientSize.Width)
                _xhciScrollHost.PerformLayout();
        }
    }

    private void RenderNetworkInspector(HardwareSystemSnapshot snap)
    {
        _networkToolbarHint.Text = L(
            "Каталог ищет драйверы по VEN и DEV выбранного PCI-адаптера.",
            "Catalog search uses the selected PCI adapter’s VEN and DEV.");

        _displayedNetworks = snap.NetworkAdapters
            .OrderBy(n => n.IsVirtual)
            .ThenBy(n => n.FriendlyName, StringComparer.OrdinalIgnoreCase)
            .ToList();

        _networkListView.BeginUpdate();
        try
        {
            _networkListView.Items.Clear();
            foreach (var nic in _displayedNetworks)
            {
                string regStr = nic.IsVirtual
                    ? "—"
                    : $"En={nic.RegistryRss.Enabled}, P={nic.RegistryRss.Profile}, B={nic.RegistryRss.BaseProcessor}..{nic.RegistryRss.MaxProcessor}, Q={nic.RegistryRss.NumQueues}, MaxP={nic.RegistryRss.MaxProcessors}";
                string liveStr = nic.IsVirtual
                    ? "—"
                    : nic.LiveCimRss is null
                        ? $"[{nic.LiveRssDiagnostic?.Code.ToString() ?? "Unavailable"}]"
                        : $"En={nic.LiveCimRss.Enabled}, P={nic.LiveCimRss.Profile}, B={nic.LiveCimRss.BaseProcessor}..{nic.LiveCimRss.MaxProcessor}, Q={nic.LiveCimRss.NumQueues}, Src={nic.LiveCimRss.CimSource?.ToString(CultureInfo.InvariantCulture) ?? "?"}";

                string drvCol = nic.DriverDetails is { } dd
                    ? $"{dd.SysFileName ?? nic.DriverFileName} · {dd.InfName ?? "INF?"} · {dd.SignatureStatus}" + (dd.HasPackageSysVersionMismatch ? " [PKG!=SYS]" : "")
                    : $"{nic.DriverFileName} ({nic.DriverVersion})";

                string diag = nic.IsVirtual
                    ? $"Virtual isolated ({nic.VirtualReason})"
                    : nic.HasRssDrift
                        ? "⚠ " + string.Join(" | ", nic.RssDriftDetails)
                        : nic.LiveCimRss is null
                            ? $"{nic.LiveRssDiagnostic?.Code}: {nic.LiveRssDiagnostic?.Reason ?? L("Нет данных", "Unavailable")}"
                            : nic.LiveRssDiagnostic is { IsOperational: false, Reason: not null }
                                ? $"ℹ {nic.LiveRssDiagnostic.Code} · {nic.LiveRssDiagnostic.Reason}"
                                : L("Нет расхождений (Source=2)", "No drift detected (Source=2)");

                var item = new ListViewItem([
                    nic.IsVirtual ? "VIRTUAL" : nic.DriverModel.ToString(),
                    nic.FriendlyName + (string.IsNullOrWhiteSpace(nic.NetConnectionName) ? "" : $" [{nic.NetConnectionName}]"),
                    drvCol,
                    regStr,
                    liveStr,
                    diag
                ]);

                item.ForeColor = nic.IsVirtual
                    ? _theme.TextMuted
                    : (nic.HasRssDrift ? _theme.StatusWarn : DpiTheme.DeviceAccent(DeviceCategory.Network));
                _networkListView.Items.Add(item);
            }
        }
        finally
        {
            _networkListView.EndUpdate();
        }

        RenderSelectedNetworkDetails();
    }

    private void RenderSelectedNetworkDetails()
    {
        _btnRealtekDownloads.Enabled = _btnMsUpdateCatalog.Enabled = false;
        if (_displayedNetworks.Count == 0)
        {
            _networkDetailsBox.Text = L("Сетевые адаптеры не найдены.", "No network adapters discovered.");
            return;
        }

        int idx = _networkListView.SelectedIndex >= 0 ? _networkListView.SelectedIndex : 0;
        idx = Math.Clamp(idx, 0, _displayedNetworks.Count - 1);
        var nic = _displayedNetworks[idx];
        _btnMsUpdateCatalog.Enabled = !nic.IsVirtual && SafetyValidators.ValidatePciInstanceId(nic.InstanceId).IsValid;
        _btnRealtekDownloads.Enabled = _btnMsUpdateCatalog.Enabled &&
            nic.InstanceId.StartsWith(@"PCI\VEN_10EC&", StringComparison.OrdinalIgnoreCase);
        var sb = new StringBuilder();
        sb.AppendLine(CultureInfo.InvariantCulture, $"{nic.FriendlyName}  •  Model={nic.DriverModel} ({nic.DriverModelEvidence})");

        if (nic.DriverDetails is { } dd)
        {
            string date = dd.DriverDate.HasValue ? dd.DriverDate.Value.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture) : "Unknown";
            sb.AppendLine(CultureInfo.InvariantCulture,
                $"SYS={dd.SysFileName ?? "?"} (file v{dd.SysFileVersion ?? "?"})  •  INF={dd.InfName ?? "?"} (pkg v{dd.PackageVersion ?? "?"}, {date})  •  Service={dd.ServiceName ?? "?"}  •  Provider={dd.Provider ?? "?"}");
            sb.AppendLine(CultureInfo.InvariantCulture,
                $"Signature={dd.SignatureStatus}  •  Signer={dd.SignerName ?? "Unknown"}  •  Source={dd.SignatureSource ?? "Unknown"}");
            if (!string.IsNullOrWhiteSpace(dd.DiagnosticNote))
                sb.AppendLine(CultureInfo.InvariantCulture, $"Driver Note: {dd.DiagnosticNote}");
        }

        if (!nic.IsVirtual)
        {
            if (nic.RssCapabilities is { } caps)
                sb.AppendLine(CultureInfo.InvariantCulture, $"RSS Capabilities: {caps.Evidence}");
            if (nic.LiveRssDiagnostic is { } ldiag)
            {
                string reasonTxt = string.IsNullOrWhiteSpace(ldiag.Reason) ? "" : $" — {ldiag.Reason}";
                sb.AppendLine(CultureInfo.InvariantCulture,
                    $"Live CIM Status: {ldiag.Code} ({ldiag.SourceDescription}, {ldiag.ElapsedMs} ms @ {ldiag.QueriedAtUtc:HH:mm:ss}Z){reasonTxt}");
            }
            if (nic.LiveCimRss is { IndirectionProcessors: { Count: > 0 } indir })
                sb.AppendLine(CultureInfo.InvariantCulture, $"IndirectionTable CPUs (Group:CPU): {string.Join(", ", indir)}");
            sb.AppendLine(L(
                "Примечание: число MSI-X IRQ не равно числу активных очередей RSS; Exovance никогда не меняет RSS автоматически.",
                "Note: MSI-X vector count does not confirm active RSS queues; Exovance never modifies RSS automatically."));
        }

        _networkDetailsBox.Text = sb.ToString();
    }

    private void OpenOfficialUrl(string url)
    {
        try
        {
            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(url) { UseShellExecute = true });
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, ex.Message, "Exovance", MessageBoxButtons.OK, MessageBoxIcon.Warning);
        }
    }

    private void UpdatePendingApplyButtonText()
    {
        int pendingCount = _deviceCards.Count(c => c.HasPendingChanges);
        _btnApplyPending.Text = pendingCount > 0
            ? $"{UiStrings.Get("BtnApply", _language)} ({pendingCount})"
            : UiStrings.Get("BtnApply", _language);
        _btnApplyPending.Enabled = pendingCount > 0 && !HasPendingReservation && !_refreshing && !_needsRefresh;
        _btnAutoPreview.Variant = pendingCount > 0 ? ExovanceButtonVariant.Secondary : ExovanceButtonVariant.PrimaryAccent;
        bool available = _snapshot is not null && pendingCount == 0 && !HasPendingReservation && !_refreshing && !_needsRefresh;
        _devicesScrollHost.Enabled = _snapshot is not null && !HasPendingReservation && !_refreshing && !_needsRefresh;
        _footerBar.Invalidate();
        _btnAutoPreview.Enabled = available && _snapshot!.Devices.Count > 0;
        _btnRestore.Enabled = _btnReset.Enabled = available && !_snapshot!.Cpu.IsMultiGroup &&
            _snapshot.Cpu.TopologySource != "Environment.ProcessorCount fallback" && _snapshot.CurrentRegistryStates.Count > 0;
    }

    private void PreviewAndApplyManualEdits()
    {
        if (_snapshot is null || HasPendingReservation) return;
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
        var profile = SelectedProfile;
        var result = _planner.BuildPlan(
            Guid.NewGuid().ToString("N"),
            profile,
            _snapshot.Cpu,
            _snapshot.Devices,
            _snapshot.CurrentRegistryStates,
            _snapshot.ReservedCpuSets);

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
        _previewOpen = true;
        try
        {
            using var dlg = new PlanDiffPreviewDialog(plan, _stateStore, _elevated, topoSummary, warnings, _palette, _language);
            dlg.ShowDialog(this);
            _needsRefresh = dlg.ApplyResult?.Status is ApplyStatus.Succeeded or ApplyStatus.RollbackPartialFailure;
            if (dlg.ApplyResult is { Status: ApplyStatus.Succeeded } applied)
                AfterApply(plan, applied, dlg.SavedBackupPath);
        }
        finally
        {
            _previewOpen = false;
            if (_needsRefresh || _rescanRequested) _ = RefreshHardwareAsync();
        }
    }

    private void ShowAuditSummary()
    {
        if (_snapshot is null) return;
        var profile = SelectedProfile;
        var report = AutoAuditEngine.Generate(
            _planner,
            profile,
            _snapshot.Cpu,
            _snapshot.Devices,
            _snapshot.CurrentRegistryStates, _snapshot.ReservedCpuSets);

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

        try
        {
            var targets = new List<SettingTarget>();
            foreach (var d in _snapshot.Devices)
            {
                if (!d.InstanceId.StartsWith("PCI\\", StringComparison.OrdinalIgnoreCase) ||
                    d.AffinityGroup != 0 || d.GpuClass == GpuClass.Virtual ||
                    d.NetworkDetails is { IsVirtual: true } or { DriverModel: NetworkDriverModel.Virtual })
                {
                    continue;
                }

                var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{d.InstanceId}";
                var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
                var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";
                targets.Add(new SettingTarget(d.InstanceId, msiKey, "MSISupported"));
                targets.Add(new SettingTarget(d.InstanceId, msiKey, "MessageNumberLimit"));
                targets.Add(new SettingTarget(d.InstanceId, affKey, "DevicePolicy"));
                targets.Add(new SettingTarget(d.InstanceId, affKey, "DevicePriority"));
                targets.Add(new SettingTarget(d.InstanceId, affKey, "AssignmentSetOverride"));

                if (d.NetworkDetails is { IsVirtual: false, ClassRegistryPath: not null } nic)
                {
                    foreach (var rv in new[] { "*RSS", "*RSSProfile", "*RssBaseProcNumber", "*RssMaxProcNumber", "*NumRssQueues", "*MaxRssProcessors" })
                    {
                        targets.Add(new SettingTarget(d.InstanceId, nic.ClassRegistryPath, rv, OperationKind.NetworkRssValue));
                    }
                }
            }

            if (_snapshot.ReservedCpuSets is { IsSupported: true })
            {
                targets.Add(ReservedCpuSetsCodec.CreateTarget());
            }

            // Skip targets that are unreadable on the live store rather than aborting the whole backup.
            var readableTargets = targets.DistinctBy(t => t.CanonicalId)
                .Where(t => _stateStore.Read(t).Kind != StateValueKind.Unknown)
                .ToList();

            if (readableTargets.Count == 0) throw new InvalidDataException(L("Нет доступных параметров для резервной копии.", "No readable settings to back up."));
            var doc = BackupSnapshotSerializer.Capture("ManualBackup", readableTargets, _stateStore);
            File.WriteAllText(sfd.FileName, BackupSnapshotSerializer.Serialize(doc));
            MessageBox.Show(this, L($"Копия сохранена ({doc.Entries.Count} параметров):\n{sfd.FileName}", $"Backup saved ({doc.Entries.Count} entries):\n{sfd.FileName}"), "Exovance Backup", MessageBoxButtons.OK, MessageBoxIcon.Information);
        }
        catch (Exception ex) when (ex is not OutOfMemoryException)
        {
            MessageBox.Show(this, ex.Message, "Backup failed", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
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
            if (_snapshot is null || _snapshot.Cpu.IsMultiGroup)
                throw new InvalidDataException(L("Восстановление недоступно на многогрупповой топологии (>64 CPU).", "Restore is unavailable on multi-group (>64 CPU) topologies."));

            var json = File.ReadAllText(ofd.FileName);
            var doc = BackupSnapshotSerializer.Deserialize(json);

            // Allow partial restore if some PCI device was moved/removed after reboot, while warning clearly.
            var presentEntries = doc.Entries
                .Where(dto =>
                {
                    var t = new SettingTarget(dto.DeviceInstanceId, dto.KeyPath, dto.ValueName, dto.OperationKind, dto.GroupNumber);
                    return dto.OperationKind == OperationKind.KernelReservedCpuSets ||
                           _snapshot.CurrentRegistryStates.ContainsKey(t.CanonicalId);
                })
                .ToList();

            if (presentEntries.Count == 0)
                throw new InvalidDataException(L("Ни одно устройство из копии не найдено в текущей конфигурации ПК.", "No backup targets match the current device scan."));

            var warnings = new List<string>();
            int skippedEntries = doc.Entries.Count - presentEntries.Count;
            if (skippedEntries > 0)
            {
                warnings.Add(L(
                    $"Пропущено параметров отсутствующих устройств: {skippedEntries} (изменился состав оборудования).",
                    $"Skipped {skippedEntries} entry(ies) for devices no longer present in the current scan."));
            }

            var filteredDoc = doc with { Entries = presentEntries };
            var plan = BackupSnapshotSerializer.BuildRestorePlan(filteredDoc, _stateStore);
            RestoreGuard.Check(plan, _snapshot.Devices, _snapshot.Cpu.Group0LogicalCount, _snapshot.Cpu);
            OpenPlanDiffAndRefreshIfApplied(plan, $"Backup '{doc.Label}' ({doc.CapturedAtUtc:u})", warnings);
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

        var text = RedactedDiagnosticsExporter.ExportSummary(_snapshot, _lastCompletedTrace, _lastCompletedRawSnapshot, LastStatus());
        try { File.WriteAllText(sfd.FileName, text, Encoding.UTF8); }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            MessageBox.Show(this, ex.Message, "Export failed", MessageBoxButtons.OK, MessageBoxIcon.Error);
            return;
        }
        MessageBox.Show(this, $"Redacted report exported:\n{sfd.FileName}", "Exovance Diagnostics", MessageBoxButtons.OK, MessageBoxIcon.Information);
    }

    private void StopRawInput()
    {
        var old = _rawWorker;
        _rawWorker = null;
        old?.Dispose();
        _btnToggleRaw.Text = UiStrings.Get("BtnStartRaw", _language);
        _rawListView.Items.Clear();
        if (_snapshot is not null && _baselineUsb is not null)
        {
            _snapshot = _snapshot with { Usb = _baselineUsb };
            if (_pageXhci.Visible) RebuildXhciCards(_snapshot);
        }
    }

    private void ToggleRawInput()
    {
        if (_rawWorker?.IsRunning == true)
        {
            StopRawInput();
            return;
        }

        _rawWorker?.Dispose();
        _rawWorker = new RawInputMonitorWorker(_snapshot?.Usb.Controllers);
        var worker = _rawWorker;
        worker.SnapshotUpdated += snap =>
        {
            if (IsDisposed || !IsHandleCreated) return;
            try
            {
                BeginInvoke(() =>
                {
                    if (!IsDisposed && worker == _rawWorker) RenderRawInputSnapshot(snap);
                });
            }
            catch (InvalidOperationException) when (!IsHandleCreated || IsDisposed || Disposing) { }
        };
        worker.MonitorFailed += error =>
        {
            if (IsDisposed || !IsHandleCreated) return;
            try
            {
                BeginInvoke(() =>
                {
                    if (worker != _rawWorker || IsDisposed) return;
                    StopRawInput();
                    _footerText = L("Ошибка Raw Input. ", "Raw Input failed. ") + error;
                    _footerBar.Invalidate();
                });
            }
            catch (InvalidOperationException) when (!IsHandleCreated || IsDisposed || Disposing) { }
        };
        _rawWorker.StartMonitoring();
        _btnToggleRaw.Text = UiStrings.Get("BtnStopRaw", _language);
    }

    private void RenderRawInputSnapshot(RawInputSnapshot snap)
    {
        if (snap.Devices.Count > 0)
        {
            _lastCompletedRawSnapshot = snap;
        }
        if (_pageRawInput.Visible)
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
        }
        if (_snapshot is not null && _baselineUsb is not null)
        {
            var mergedUsb = XhciLiveTelemetryMerger.MergeAndReanalyze(_baselineUsb, snap);
            _snapshot = _snapshot with { Usb = mergedUsb };
            if (_pageXhci.Visible) RebuildXhciCards(_snapshot);
        }
    }

    private CoreMapViewMode SelectedCoreMapMode => (CoreMapViewMode)Math.Clamp(_coreMapModeSelector.SelectedIndex, 0, 7);

    private void RenderCoreMap()
    {
        if (_snapshot is null) return;
        var mode = SelectedCoreMapMode;
        var telemetry = BuildCoreMapTelemetry(_lastTrace);
        CoreMapSnapshot mapSnap;

        switch (mode)
        {
            case CoreMapViewMode.StandardPreview:
            {
                var std = _planner.BuildPlan("preview-std", OptimizationProfile.Standard, _snapshot.Cpu, _snapshot.Devices, _snapshot.CurrentRegistryStates, _snapshot.ReservedCpuSets);
                mapSnap = CoreMapAnalyzer.BuildFromPlannedDecisions(_snapshot.Cpu, std, _snapshot.ReservedCpuSets, telemetry, mode);
                break;
            }
            case CoreMapViewMode.CompactPreview:
            {
                var cmp = _planner.BuildPlan("preview-cmp", OptimizationProfile.Compact, _snapshot.Cpu, _snapshot.Devices, _snapshot.CurrentRegistryStates, _snapshot.ReservedCpuSets);
                mapSnap = CoreMapAnalyzer.BuildFromPlannedDecisions(_snapshot.Cpu, cmp, _snapshot.ReservedCpuSets, telemetry, mode);
                break;
            }
            case CoreMapViewMode.CompetitivePreview:
            {
                var beta = _planner.BuildPlan("preview-beta", OptimizationProfile.Competitive, _snapshot.Cpu, _snapshot.Devices, _snapshot.CurrentRegistryStates, _snapshot.ReservedCpuSets);
                mapSnap = CoreMapAnalyzer.BuildFromPlannedDecisions(_snapshot.Cpu, beta, _snapshot.ReservedCpuSets, telemetry, mode);
                break;
            }
            case CoreMapViewMode.ReservedCpuSets:
                mapSnap = CurrentLayout(_snapshot, mode, "Reserved CPU Sets");
                break;
            case CoreMapViewMode.DpcDistribution:
                mapSnap = CurrentLayout(_snapshot, mode, "DPC Distribution");
                break;
            case CoreMapViewMode.IsrDistribution:
                mapSnap = CurrentLayout(_snapshot, mode, "ISR Distribution");
                break;
            case CoreMapViewMode.CombinedView:
                mapSnap = CurrentLayout(_snapshot, mode, "Combined View");
                break;
            default:
                mapSnap = CurrentLayout(_snapshot);
                _liveCoreMap = mapSnap;
                break;
        }

        bool isReservedMode = mode == CoreMapViewMode.ReservedCpuSets;
        _reservedBar.Visible = isReservedMode;
        bool canEditReserved = isReservedMode && CanEditReservation;
        _coreMapControl.SetReservedEditState(canEditReserved, _stagedReservedCpus);
        UpdateReservedBarState();

        _coreMapControl.BindSnapshot(mapSnap);
        _coreMapStatsLabel.Text = mode switch
        {
            CoreMapViewMode.ReservedCpuSets =>
                L($"Резерв: {_stagedReservedCpus.Count}/{mapSnap.Cells.Count}   •   В реестре: {mapSnap.ReservedCoreCount}   •   {(_snapshot.ReservedCpuSets?.IsSupported == true ? "Экспериментально" : "Только чтение")}",
                  $"Staged: {_stagedReservedCpus.Count}/{mapSnap.Cells.Count}   •   Registry: {mapSnap.ReservedCoreCount}   •   {(_snapshot.ReservedCpuSets?.IsSupported == true ? "Experimental" : "Read-Only")}"),
            CoreMapViewMode.DpcDistribution or CoreMapViewMode.IsrDistribution =>
                _lastTrace is null
                    ? L("Нет ETW-замера — нажмите «Замер ISR/DPC (10 с)»", "No ETW capture yet — click 'ISR / DPC · 10 s'")
                    : L($"Событий: {_lastTrace.ProcessedEvents:N0}   •   Потери: {_lastTrace.Lost} событий / {_lastTrace.RealTimeBuffersLost} буф.   •   DPC P99: {(_lastTrace.OverallDpc?.IsApproximate == true ? "~" : "")}{(_lastTrace.OverallDpc?.P99Us?.ToString("F2", CultureInfo.InvariantCulture) ?? "N/A")} µs   •   ISR P99: {(_lastTrace.OverallIsr?.IsApproximate == true ? "~" : "")}{(_lastTrace.OverallIsr?.P99Us?.ToString("F2", CultureInfo.InvariantCulture) ?? "N/A")} µs",
                        $"Events: {_lastTrace.ProcessedEvents:N0}   •   Lost: {_lastTrace.Lost} events / {_lastTrace.RealTimeBuffersLost} buffers   •   DPC P99: {(_lastTrace.OverallDpc?.IsApproximate == true ? "~" : "")}{(_lastTrace.OverallDpc?.P99Us?.ToString("F2", CultureInfo.InvariantCulture) ?? "N/A")} µs   •   ISR P99: {(_lastTrace.OverallIsr?.IsApproximate == true ? "~" : "")}{(_lastTrace.OverallIsr?.P99Us?.ToString("F2", CultureInfo.InvariantCulture) ?? "N/A")} µs"),
            _ =>
                L($"Закреплено CPU: {mapSnap.PinnedCoreCount}/{mapSnap.Cells.Count}   •   CPU 0: {mapSnap.Core0DeviceCount}   •   Коллизии: {mapSnap.CollisionCoreCount}   •   Резерв: {mapSnap.ReservedCoreCount}",
                  $"Pinned CPUs: {mapSnap.PinnedCoreCount}/{mapSnap.Cells.Count}   •   Core 0: {mapSnap.Core0DeviceCount}   •   Collisions: {mapSnap.CollisionCoreCount}   •   Reserved: {mapSnap.ReservedCoreCount}")
                + (mapSnap.CompactSharedCount > 0 ? $"   •   Compact: {mapSnap.CompactSharedCount}" : "")
        };
        _coreMapStatsLabel.ForeColor = mapSnap.Issues.Any(i => i.Severity == CoreMapIssueSeverity.Critical)
            ? _theme.StatusCritical
            : mapSnap.Issues.Count > 0 ? _theme.StatusWarn : _theme.StatusOk;
    }

    private void UpdateReservedBarState()
    {
        if (_snapshot?.ReservedCpuSets is not { } rcs)
        {
            _reservedStatusLabel.Text = L("ReservedCpuSets: нет данных.", "ReservedCpuSets: unavailable.");
            _btnReservedApply.Enabled = _btnReservedClear.Enabled = _btnReservedReset.Enabled = false;
            return;
        }

        bool editable = CanEditReservation;
        bool dirty = !_stagedReservedCpus.SetEquals(rcs.LogicalProcessors);
        _btnReservedApply.Enabled = editable && dirty;
        _btnReservedClear.Enabled = editable && rcs.ValueExists;
        _btnReservedReset.Enabled = editable && dirty;

        string regTxt = rcs.RawStateKind == StateValueKind.Unknown ? L("Нет данных", "Unknown") : rcs.ValueExists
            ? $"{rcs.RawHexDisplay} ({ReservedCpuSetsCodec.FormatProcessorList(rcs.LogicalProcessors)})"
            : L("Отсутствует", "Absent");
        string apiTxt = !ReservedCpuSetsGuard.HasLiveMapping(_snapshot.Cpu) ? L("Нет данных", "Unknown") : $"RealTime={ReservedCpuSetsCodec.FormatProcessorList(rcs.EffectiveLiveRealTime)}, Alloc={ReservedCpuSetsCodec.FormatProcessorList(rcs.EffectiveLiveAllocated)}, Parked={ReservedCpuSetsCodec.FormatProcessorList(rcs.EffectiveLiveParked)}";
        string warn = rcs.IsSupported ? "" : L("Только чтение · ", "Read-only · ");
        _hints.SetToolTip(_reservedStatusLabel, rcs.Warning ?? L(
            "Экспериментальная настройка. Флаги Windows не подтверждают действие маски из реестра.",
            "Experimental. Windows CPU Set flags do not confirm the effect of this registry mask."));

        _reservedStatusLabel.Text = warn + L($"Реестр: {regTxt}   •   API: {apiTxt}", $"Registry: {regTxt}   •   Live API: {apiTxt}");
        _reservedStatusLabel.ForeColor = !editable || !string.IsNullOrWhiteSpace(rcs.Warning) ? _theme.StatusWarn : _theme.ReservedCpu;
    }

    internal void ToggleStagedReservedCpu(int globalCpuIndex)
    {
        if (!CanEditReservation) return;
        if (!_stagedReservedCpus.Add(globalCpuIndex))
        {
            _stagedReservedCpus.Remove(globalCpuIndex);
        }
        UpdatePendingApplyButtonText();
        RenderCoreMap();
    }

    internal void ResetStagedReservedCpuSets()
    {
        if (_snapshot?.ReservedCpuSets is not { } rcs) return;
        _stagedReservedCpus.Clear();
        foreach (int idx in rcs.LogicalProcessors) _stagedReservedCpus.Add(idx);
        UpdatePendingApplyButtonText();
        RenderCoreMap();
    }

    private void PreviewAndClearReservedCpuSets()
    {
        if (_snapshot?.ReservedCpuSets is not { } rcs) return;
        PreviewReservedCpuSetsSelection(Array.Empty<int>(), rcs);
    }

    private void PreviewAndApplyReservedCpuSets()
    {
        if (_snapshot?.ReservedCpuSets is not { } rcs) return;
        PreviewReservedCpuSetsSelection(_stagedReservedCpus.OrderBy(i => i).ToArray(), rcs);
    }

    private void PreviewReservedCpuSetsSelection(IReadOnlyList<int> selected, ReservedCpuSetSnapshot current)
    {
        if (_snapshot is null || !CanEditReservation) return;
        var provider = new ReservedCpuSetsProvider(_snapshot.Cpu);
        var plan = provider.BuildPlan(current, selected);
        var validation = provider.Validate(plan);
        if (!validation.IsValid)
        {
            MessageBox.Show(
                this,
                L("Изменение ReservedCpuSets заблокировано проверкой безопасности:\n\n", "ReservedCpuSets write blocked by safety validation:\n\n") +
                string.Join("\n", validation.Errors),
                "Exovance ReservedCpuSets",
                MessageBoxButtons.OK,
                MessageBoxIcon.Warning);
            return;
        }

        if (plan.ExecutionPlan is null) return;
        OpenPlanDiffAndRefreshIfApplied(
            plan.ExecutionPlan,
            $"{_snapshot.Cpu.BrandName} ({_snapshot.Cpu.TotalPhysicalCores}C/{_snapshot.Cpu.TotalLogicalCount}T) · ReservedCpuSets",
            _language == UiLanguage.Ru
                ? validation.Warnings.Select(RussianReservationWarning).ToArray()
                : validation.Warnings);
    }

    private static string RussianReservationWarning(string warning)
    {
        if (warning.StartsWith("Asymmetric SMT", StringComparison.Ordinal))
            return "Выбрана только часть потоков физического ядра. SMT-потоки используют общие ресурсы.";
        if (warning.StartsWith("Reserving CPU 0", StringComparison.Ordinal))
            return "На CPU 0 часто выполняются системные задачи. Лучше оставить его свободным.";
        if (warning.StartsWith("Changes to Reserved", StringComparison.Ordinal))
            return "После записи перезагрузите Windows. Действие экспериментальной маски зависит от системы.";
        return warning;
    }

    private void RenderSelectedCoreDetails(CoreMapCellSummary? cell)
    {
        if (cell is null)
        {
            _coreMapInspectorBox.Text = L(
                "Нажмите на любую карточку CPU выше, чтобы увидеть физическое ядро, SMT-соседа, CPPC, ReservedCpuSets и статистику ISR/DPC.",
                "Click any CPU tile above to inspect physical core, SMT partner, CPPC rating, ReservedCpuSets, and ISR/DPC statistics.");
            return;
        }

        var c = cell.Cpu;
        var sb = new StringBuilder();
        string l3Text = c.L3CacheBytes > 0 ? $"{c.L3CacheBytes / (1024 * 1024)} MB (Domain {c.L3CacheDomainId})" : (c.L3CacheDomainId >= 0 ? $"Domain {c.L3CacheDomainId}" : "N/A");
        string cpuSetIdText = c.CpuSetId != 0 ? $"0x{c.CpuSetId:X} ({c.CpuSetId})" : "Unknown";
        string smtText = c.SmtPartnerGlobalIndex.HasValue
            ? $"CPU {c.SmtPartnerGlobalIndex.Value} ({(c.IsSmtSibling ? L("вторичный поток", "Secondary SMT") : L("основной поток", "Primary"))})"
            : L("Нет", "None");
        string cppcText = c.CppcHighestPerformance.HasValue
            ? $"Nominal={c.CppcNominalPerformance?.ToString(CultureInfo.InvariantCulture) ?? "N/A"}, Highest={c.CppcHighestPerformance.Value}"
            : "N/A";

        sb.AppendLine(CultureInfo.InvariantCulture,
            $"Logical CPU {c.IndexInGroup} (Global #{c.GlobalIndex})  •  Physical Core #{c.PhysicalCoreId}  •  Group {c.Group}  •  CPU Set ID: {cpuSetIdText}");
        sb.AppendLine(CultureInfo.InvariantCulture,
            $"Core Type: {c.Tier}  •  EfficiencyClass: {c.EfficiencyClass}  •  SMT Partner: {smtText}  •  CPPC: {cppcText}");
        sb.AppendLine(CultureInfo.InvariantCulture,
            $"CCD: {c.CcdIndex}  •  NUMA Node: {c.NumaNode}  •  L3 Cache: {l3Text}");

        string regRes = cell.IsReservedInRegistry ? L("Да (реестр)", "Yes (registry)") : L("Нет", "No");
        string apiRes = c.CpuSetId == 0 ? "N/A" : $"RealTime={(c.IsRealTime ? "Yes" : "No")}, Allocated={(c.IsAllocated ? "Yes" : "No")}, Parked={(c.IsParked ? "Yes" : "No")}";
        sb.AppendLine(CultureInfo.InvariantCulture, $"ReservedCpuSets: {regRes}  •  Windows API (GetSystemCpuSetInformation): {apiRes}");

        if (cell.Assignments.Count == 0)
        {
            sb.AppendLine(L("Назначенные устройства: нет явной маски IRQ (планировщик Windows).", "Assigned Devices: No explicit IRQ affinity mask."));
        }
        else
        {
            sb.AppendLine(L("Назначенные устройства:", "Assigned Devices:") + " " +
                string.Join(" | ", cell.Assignments.Select(a => $"[{a.Category}] {a.FriendlyName} (Prio={a.Priority}, {(a.IsPlannedOverlay ? "Planned" : "Live")})")));
        }

        if (cell.Telemetry is { } tel)
        {
            static string FmtV(double? v, string prefix = "") => v.HasValue ? prefix + v.Value.ToString("F2", CultureInfo.InvariantCulture) : "N/A";
            static string FmtM(CoreMapTelemetryMetric m) => m.Count == 0
                ? "N/A (0 events)"
                : string.Create(CultureInfo.InvariantCulture,
                    $"Count={m.Count:N0}, Mean={FmtV(m.MeanUs)} µs, P50={FmtV(m.MedianUs, m.IsApproximate ? "~" : "")}, P95={FmtV(m.P95Us, m.IsApproximate ? "~" : "")}, P99={FmtV(m.P99Us, m.IsApproximate ? "~" : "")}, P99.9={(m.IsInsufficientForP999 ? "low-N " : "")}{FmtV(m.P999Us, m.IsApproximate ? "~" : "")}, Max={FmtV(m.MaxUs)} µs");
            sb.AppendLine(CultureInfo.InvariantCulture, $"DPC: {FmtM(tel.Dpc)}");
            sb.AppendLine(CultureInfo.InvariantCulture, $"ISR: {FmtM(tel.Isr)}");
            sb.AppendLine(L(
                "Примечание: DPC/ISR на этом CPU не доказывают принадлежность конкретному устройству без привязки модуля драйвера; это время обработчика, не полный Input Lag.",
                "Note: DPC/ISR activity on this CPU does not attribute a driver to a pinned device by CPU match alone; values are handler durations, not full Input Lag."));
        }
        else
        {
            sb.AppendLine("ISR / DPC: N/A (" + L("запустите 10-секундный замер ETW", "run 10s ETW capture") + ")");
        }

        if (cell.CompactShared) sb.AppendLine(L("Compact · Запланировано совместное использование CPU.", "Compact · Intentional shared CPU."));
        if (cell.HasAnyWarning)
        {
            sb.AppendLine(CultureInfo.InvariantCulture,
                $"{L("Конфликты/Предупреждения: ", "Conflicts/Warnings: ")}DirectCollision={cell.HasDirectCollision}, SmtSibling={cell.HasSmtSiblingCollision}, Core0={cell.IsCore0Warning}, VCacheCCD={cell.IsVCacheCcdContention}, LP-E={cell.IsLpELatencyWarning}, IrqOnReserved={cell.HasReservedIrqOverlap}");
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
            Interlocked.Increment(ref _scanGeneration);
            _usbHotplugWatcher?.Dispose();
            _usbHotplugWatcher = null;
            _hotplugDebounceTimer.Stop();
            _hotplugDebounceTimer.Dispose();
            _hints.Dispose();
            _rawWorker?.Dispose();
        }
        base.Dispose(disposing);
        if (disposing) _theme.Dispose();
    }
}
