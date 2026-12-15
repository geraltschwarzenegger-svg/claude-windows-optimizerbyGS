using System.Globalization;
using Exovance.Core;
using Exovance.Optimization;

namespace Exovance.UI;

/// <summary>
/// Displays IRQ affinity by physical core, per-device settings, USB ports and physical NIC RSS options.
/// </summary>
public sealed class DeviceCardControl : Panel
{
    private readonly int?[] _msiLimitOptions;
    private readonly ToolTip _tips = new() { AutoPopDelay = 12000 };

    protected override void Dispose(bool disposing)
    {
        if (disposing) _tips.Dispose();
        base.Dispose(disposing);
    }

    private static readonly (string Label, int Value)[] RssProfileOptions =
    [
        ("Closest (1)", 1),
        ("Closest Static (2)", 2),
        ("NUMA (3)", 3),
        ("NUMA Static (4)", 4),
        ("Conservative (5)", 5),
        ("Balanced (6)", 6)
    ];
    [System.ComponentModel.DesignerSerializationVisibility(System.ComponentModel.DesignerSerializationVisibility.Hidden)]
    internal bool MatchesFilter { get; set; } = true;
    private UiLanguage _language;
    private string L(string ru, string en) => _language == UiLanguage.Ru ? ru : en;
    internal void SetLanguage(UiLanguage language)
    {
        _language = language;
        _tips.SetToolTip(_tglMsi, L("Разрешает прерывания сообщениями. Выбор MSI или MSI-X зависит от Windows и драйвера.", "Allows message interrupts. Windows and the driver select MSI or MSI-X."));
        _tips.SetToolTip(_cmbMsiLimit, L("Потолок числа сообщений, не частота. По умолчанию выбор остаётся за драйвером.", "Upper bound on messages, not a rate. Driver default removes the override."));
        _tips.SetToolTip(_cmbPolicy, L("Выбранные CPU (SpecCPU) задают маску прерываний устройства.", "Selected CPUs (SpecCPU) uses the checked processors for this device."));
        _tips.SetToolTip(_cmbPriority, L("Приоритет прерываний устройства. Приоритет игры не меняется.", "Device interrupt priority. Does not change game process priority."));
        _tips.SetToolTip(_affinityGrid, L("В одной рамке находятся потоки одного ядра.", "Threads inside one frame share a physical core."));
        _btnRevert.Text = L("Отменить правки", "Undo edits");
        _tglMsi.UnavailableText = L("Недоступно", "Unavailable");
        _tglMsi.OnText = L("Включено", "Enabled");
        _tglMsi.OffText = L("Не задано / выкл.", "Unset / off");
        _cmbMsiLimit.Items[0] = L("По умолчанию", "Driver default");
        _cmbPriority.FormatItem = item => item switch
        {
            IrqPriority.High => L("Высокий", "High"),
            IrqPriority.Normal => L("Обычный", "Normal"),
            IrqPriority.Low => L("Низкий", "Low"),
            _ => L("По умолчанию", "Default")
        };
        _cmbPolicy.FormatItem = item => item switch
        {
            IrqPolicy.SpecifiedProcessors => L("Выбранные CPU", "Selected CPUs"),
            IrqPolicy.MachineDefault => L("По умолчанию", "System default"),
            IrqPolicy.AllCloseProcessors => L("Все локальные CPU (NUMA)", "All local CPUs (NUMA)"),
            IrqPolicy.OneCloseProcessor => L("Один локальный CPU (NUMA)", "One local CPU (NUMA)"),
            IrqPolicy.AllProcessorsInMachine => L("Все CPU", "All CPUs"),
            _ => L("Распределять MSI по CPU", "Spread MSI messages across CPUs")
        };
        if (_cmbRssMode is not null)
        {
            _cmbRssMode.SetItems([L("Без изменений", "Keep current"), L("Настроить RSS", "Custom RSS"), L("Отключить RSS", "Disable RSS")], _cmbRssMode.SelectedIndex);
        }
        Invalidate(true);
    }

    private DpiTheme _theme;
    private readonly PciDeviceSnapshot _device;
    private readonly bool _isReadOnly;
    private readonly bool _hasRssEditor;
    private readonly IReadOnlyList<UsbEndpointNode> _sortedUsbEndpoints;
    private bool _suppressEvents;
    private ulong InitialMask => _device.IrqPolicy == IrqPolicy.SpecifiedProcessors
        ? _device.AffinityMask ?? 0UL : 0UL;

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
    private int _initialRssIndex;

    private ExovanceDropdown? _cmbRssBase;
    private ExovanceDropdown? _cmbRssMax;
    private ExovanceDropdown? _cmbRssQueues;
    private ExovanceDropdown? _cmbRssMaxProcs;
    private int[] _rssQueueValues = Array.Empty<int>();

    public event EventHandler? PendingStateChanged;

    public PciDeviceSnapshot Device => _device;
    public bool IsReadOnly => _isReadOnly;
    public bool HasRssEditor => _hasRssEditor;
    public bool HasPendingChanges { get; private set; }

    public DeviceCardControl(DpiTheme theme, PciDeviceSnapshot device, IReadOnlyList<LogicalCpuInfo> group0Cpus, bool readOnly = false)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        _device = device ?? throw new ArgumentNullException(nameof(device));
        ArgumentNullException.ThrowIfNull(group0Cpus);

        _msiLimitOptions = new int?[] { null, 1, 2, 4, 8, 16, 32 }
            .Where(n => n is null || SafetyValidators.ValidateMsiRequest(true, n, device.MsiCapability, device.MsiMaxSupported, device.SupportsIntx).IsValid)
            .Append(device.MsiLimit).Distinct().Order().ToArray();
        _isReadOnly = readOnly || device.AffinityGroup != 0 || !SafetyValidators.ValidatePciInstanceId(device.InstanceId).IsValid ||
                      device.NetworkDetails?.IsVirtual == true || device.GpuClass == GpuClass.Virtual;
        _hasRssEditor = !_isReadOnly && device.Category == DeviceCategory.Network &&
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
        BackColor = theme.BgCard;

        _affinityGrid = new CpuAffinityGridControl(theme) { Enabled = !_isReadOnly };
        _affinityGrid.BindTopology(group0Cpus, InitialMask);

        _tglMsi = new ExovanceToggle(theme, device.MsiEnabled)
        {
            Enabled = !_isReadOnly && device.MsiCapability != MsiCapability.None,
            OnText = "Enabled",
            OffText = "Not enabled"
        };
        _tglMsi.CheckedChanged += (_, _) => { if (!_suppressEvents) RecomputePending(); };

        _cmbMsiLimit = new ExovanceDropdown(theme)
        {
            Enabled = !_isReadOnly && device.MsiCapability != MsiCapability.None
        };
        _cmbMsiLimit.SetItems(
            _msiLimitOptions.Select(o => (object)(o.HasValue ? SafetyValidators.ValidateMsiRequest(true, o, device.MsiCapability, device.MsiMaxSupported, device.SupportsIntx).IsValid
                ? o.Value.ToString(CultureInfo.InvariantCulture) : $"{o}  (legacy)" : "Driver default")),
            Math.Max(0, Array.IndexOf(_msiLimitOptions, device.MsiLimit)));
        _cmbMsiLimit.SelectedIndexChanged += (_, _) => { if (!_suppressEvents) RecomputePending(); };

        _cmbPolicy = new ExovanceDropdown(theme) { Enabled = !_isReadOnly };
        var policies = Enum.GetValues<IrqPolicy>().Cast<object>().ToList();
        _cmbPolicy.SetItems(policies, Math.Max(0, policies.IndexOf(device.IrqPolicy)));
        _cmbPolicy.SelectedIndexChanged += (_, _) =>
        {
            if (_suppressEvents) return;
            // Non-specific policies remove the mask. Keep the CPU selection in sync with the preview.
            _suppressEvents = true;
            try
            {
                _affinityGrid.AffinityMask = GetSelectedPolicy() == IrqPolicy.SpecifiedProcessors
                    ? InitialMask : 0UL;
            }
            finally
            {
                _suppressEvents = false;
            }
            RecomputePending();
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

        SetLanguage(_language);
        UpdateTheme(theme);
    }

    private void BuildRssEditorSection(int group0CpuCount)
    {
        var nic = _device.NetworkDetails!;
        var rss = nic.RegistryRss;
        int maxCpu = Math.Max(0, group0CpuCount - 1);

        _rssPanel = new DoubleBufferedPanel();
        _rssPanel.Paint += PaintRssPanel;

        _cmbRssMode = new ExovanceDropdown(_theme) { Enabled = rss.Enabled.HasValue || nic.LiveCimRss?.Enabled.HasValue == true };
        _cmbRssMode.SetItems(["Keep Current (Safe)", "Custom RSS Bounds", "Disable RSS (*RSS=0)"], 0);

        _cmbRssProfile = new ExovanceDropdown(_theme);
        var observedProfile = rss.Profile ?? nic.LiveCimRss?.Profile;
        _initialRssIndex = Array.FindIndex(RssProfileOptions, p => p.Value == observedProfile);
        var labels = RssProfileOptions.Select(p => (object)p.Label).ToList();
        if (_initialRssIndex < 0)
        {
            _initialRssIndex = labels.Count;
            labels.Add(observedProfile.HasValue ? $"? ({observedProfile})" : "—");
        }
        _cmbRssProfile.SetItems(labels, _initialRssIndex);

        var cpuOptions = Enumerable.Range(0, group0CpuCount).Select(i => (object)$"CPU {i}").ToList();
        int baseDefault = Math.Clamp(rss.BaseProcessor ?? Math.Min(2, maxCpu), 0, maxCpu);
        int maxDefault = Math.Clamp(rss.MaxProcessor ?? Math.Min(Math.Max(2, baseDefault + 2), maxCpu), 0, maxCpu);

        _cmbRssBase = new ExovanceDropdown(_theme);
        _cmbRssBase.SetItems(cpuOptions, baseDefault);

        _cmbRssMax = new ExovanceDropdown(_theme);
        _cmbRssMax.SetItems(cpuOptions, maxDefault);

        var caps = nic.RssCapabilities;
        _rssQueueValues = caps?.SupportedQueueValues is { Count: > 0 } supportedQueues
            ? supportedQueues.ToArray()
            : Enumerable.Range(
                Math.Max(1, caps?.MinQueues ?? 1),
                Math.Max(1, Math.Clamp(caps?.MaxQueues ?? group0CpuCount, 1, 16) - Math.Max(1, caps?.MinQueues ?? 1) + 1)).ToArray();

        if (rss.NumQueues is int curQ && curQ > 0 && !_rssQueueValues.Contains(curQ))
        {
            _rssQueueValues = _rssQueueValues.Append(curQ).OrderBy(x => x).ToArray();
        }

        var queueOptions = _rssQueueValues.Select(i => (object)i.ToString(CultureInfo.InvariantCulture)).ToList();
        int initialQIdx = rss.NumQueues.HasValue ? Array.IndexOf(_rssQueueValues, rss.NumQueues.Value) : -1;
        if (initialQIdx < 0) initialQIdx = Math.Clamp(Array.IndexOf(_rssQueueValues, 2), 0, Math.Max(0, queueOptions.Count - 1));
        _cmbRssQueues = new ExovanceDropdown(_theme);
        _cmbRssQueues.SetItems(queueOptions, initialQIdx);

        var maxProcOptions = Enumerable.Range(1, Math.Clamp(group0CpuCount, 1, 16)).Select(i => (object)i.ToString(CultureInfo.InvariantCulture)).ToList();
        _cmbRssMaxProcs = new ExovanceDropdown(_theme);
        _cmbRssMaxProcs.SetItems(maxProcOptions, Math.Clamp((rss.MaxProcessors ?? 2) - 1, 0, maxProcOptions.Count - 1));

        void OnRssChanged(object? s, EventArgs e)
        {
            if (s == _cmbRssMode && _cmbRssMode.SelectedIndex == 0)
                _cmbRssProfile.SelectedIndex = _initialRssIndex;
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
        string title = _cmbRssMode!.SelectedIndex == 1 && !_cmbRssBase!.Enabled
            ? L("RSS   /   Для ручного диапазона выбери профиль 1–5", "RSS   /   Choose profile 1–5 for manual CPU bounds")
            : $"RSS   /   {L("Драйвер", "Driver")}  {nic.DriverFileName} ({nic.DriverModel})";
        TextRenderer.DrawText(g, title, _theme.FontBodyBold, new Point(p, _theme.Px(8)), DpiTheme.DeviceAccent(DeviceCategory.Network), TextFormatFlags.NoPrefix);

        if (nic.HasRssDrift)
        {
            string drift = "⚠ " + string.Join(" | ", nic.RssDriftDetails);
            var driftRect = new Rectangle(p, _theme.Px(28), Math.Max(40, _rssPanel.Width - (p * 2)), _theme.Px(18));
            TextRenderer.DrawText(g, drift, _theme.FontSmall, driftRect, _theme.StatusWarn, TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
        }


        DrawInlineLabel(g, L("Режим", "Mode"), _cmbRssMode!);
        DrawInlineLabel(g, L("Профиль", "Profile"), _cmbRssProfile!);
        DrawInlineLabel(g, L("С CPU", "First CPU"), _cmbRssBase!);
        DrawInlineLabel(g, L("По CPU", "Last CPU"), _cmbRssMax!);
        DrawInlineLabel(g, L("Очереди", "Queues"), _cmbRssQueues!);
        DrawInlineLabel(g, L("Лимит CPU", "CPU limit"), _cmbRssMaxProcs!);
    }

    private void DrawInlineLabel(Graphics g, string label, Control target)
    {
        int y = target.Top + _theme.Px(5);
        int w = TextRenderer.MeasureText(label, _theme.FontSmall).Width;
        TextRenderer.DrawText(g, label, _theme.FontSmall, new Point(Math.Max(4, target.Left - w - _theme.Px(4)), y), _theme.TextSecondary, TextFormatFlags.NoPrefix);
    }

    private void UpdateRssInputEnabledState()
    {
        if (!_hasRssEditor || _cmbRssMode is null) return;
        bool custom = _cmbRssMode.SelectedIndex == 1;
        _cmbRssProfile!.Enabled = custom;
        // Balanced (6) does not allow explicit RSS bounds. Keep it visible,
        // never silently coerce it or an unknown value to another profile.
        custom = custom && _cmbRssProfile.SelectedIndex is >= 0 and < 5;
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

        int profIdx = _cmbRssProfile!.SelectedIndex;
        int qIdx = Math.Clamp(_cmbRssQueues!.SelectedIndex, 0, Math.Max(0, _rssQueueValues.Length - 1));
        int? selectedQueues = _rssQueueValues.Length > 0 ? _rssQueueValues[qIdx] : Math.Max(1, _cmbRssQueues.SelectedIndex + 1);
        return new ManualRssEdit(
            mode,
            profIdx >= 0 && profIdx < RssProfileOptions.Length ? RssProfileOptions[profIdx].Value : null,
            Math.Max(0, _cmbRssBase!.SelectedIndex),
            Math.Max(0, _cmbRssMax!.SelectedIndex),
            selectedQueues,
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
            _cmbMsiLimit.SelectedIndex = Math.Max(0, Array.IndexOf(_msiLimitOptions, _device.MsiLimit));
            _cmbPolicy.SelectedItem = _device.IrqPolicy;
            _cmbPriority.SelectedItem = _device.IrqPriority;
            _affinityGrid.AffinityMask = InitialMask;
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
            BackColor = _theme.BgCard;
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

        int bodyTop = _theme.Px(72);

        // Reserve enough space for the settings before choosing the grid column count.
        _affinityGrid.Location = new Point(innerLeft, bodyTop);
        _affinityGrid.FitWidth(Math.Max(_theme.Px(240), usableW - _theme.Px(342)));
        int gridW = _affinityGrid.PreferredCompactWidth;

        // 2. Balanced Settings Well on the Right (fills remaining width cleanly without awkward dead gap)
        int swLeft = innerLeft + gridW + _theme.Px(16);
        int settingsWellW = Math.Max(_theme.Px(300), usableW - gridW - _theme.Px(16));
        int swPad = _theme.Px(16);
        int labelW = _theme.Px(112);
        int ctrlLeft = swLeft + swPad + labelW;
        int ctrlW = Math.Max(_theme.Px(144), settingsWellW - (swPad * 2) - labelW);
        int ctrlH = _theme.Px(32);
        int rowStep = _theme.Px(40);
        int ry = bodyTop + _theme.Px(8);

        _tglMsi.SetBounds(ctrlLeft, ry, ctrlW, ctrlH);
        ry += rowStep;
        _cmbMsiLimit.SetBounds(ctrlLeft, ry, ctrlW, ctrlH);
        ry += rowStep;
        _cmbPolicy.SetBounds(ctrlLeft, ry, ctrlW, ctrlH);
        ry += rowStep;
        _cmbPriority.SetBounds(ctrlLeft, ry, ctrlW, ctrlH);
        ry += rowStep;

        int wellContentH = (ry - bodyTop) + (HasPendingChanges ? _theme.Px(36) : 0);
        if (HasPendingChanges)
        {
            _btnRevert.SetBounds(ctrlLeft, ry, ctrlW, _theme.Px(29));
        }

        _settingsWellRect = new Rectangle(swLeft, bodyTop, settingsWellW, Math.Max(_affinityGrid.Height, wellContentH));

        int bottomY = Math.Max(_affinityGrid.Bottom, _settingsWellRect.Bottom) + _theme.Px(12);

        // 3. Structured Visual Connected USB Peripherals Deck (for xHCI cards!)
        _usbPortCardRects.Clear();
        _usbDeckRect = Rectangle.Empty;

        if (_device.XhciDetails is not null)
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
            int ch = _theme.Px(30);
            int half = usableW / 2;
            int baseX = _theme.Px(88);
            int columns = usableW < _theme.Px(800) ? 2 : 4;
            int slot = usableW / columns;
            int second = rssTopRow + ch + _theme.Px(8);
            _cmbRssMode!.SetBounds(baseX, rssTopRow, half - baseX - _theme.Px(8), ch);
            _cmbRssProfile!.SetBounds(half + baseX, rssTopRow, half - baseX - _theme.Px(12), ch);
            int j = 0;
            foreach (var control in new[] { _cmbRssBase!, _cmbRssMax!, _cmbRssQueues!, _cmbRssMaxProcs! })
            {
                control.SetBounds(baseX + slot * (j % columns), second + (j / columns) * (ch + _theme.Px(8)),
                    slot - baseX - _theme.Px(12), ch);
                j++;
            }
            int rssH = _cmbRssMaxProcs!.Bottom + _theme.Px(12);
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

        int P(int n) => _theme.Px(n);
        int innerLeft = P(22);
        int right = Width - P(22);
        var symbol = _device.Category switch
        {
            DeviceCategory.Gpu => Symbol.Gpu,
            DeviceCategory.UsbXhci => Symbol.Usb,
            DeviceCategory.Audio => Symbol.Audio,
            DeviceCategory.Storage => Symbol.Storage,
            DeviceCategory.Network => Symbol.Network,
            _ => Symbol.Devices
        };
        var color = DpiTheme.DeviceAccent(_device.Category);
        DpiTheme.FillAndDrawRounded(g, new Rectangle(P(7), P(14), P(4), Height - P(28)), P(2),
            color, Color.Transparent, 0);
        DpiTheme.FillAndDrawRounded(g, _settingsWellRect, P(9), _theme.BgInset, _theme.BorderInset, Math.Max(1f, _theme.Scale));
        DpiTheme.FillAndDrawRounded(g, new Rectangle(innerLeft, P(16), P(40), P(40)), P(9), Color.FromArgb(25, color), Color.Transparent, 0);
        Symbols.Draw(g, symbol, new Rectangle(innerLeft + P(8), P(24), P(24), P(24)), color);
        const TextFormatFlags flags = TextFormatFlags.VerticalCenter | TextFormatFlags.SingleLine |
            TextFormatFlags.NoPadding | TextFormatFlags.NoPrefix | TextFormatFlags.EndEllipsis;
        string status = HasPendingChanges ? L("Изменено", "Edited") : _isReadOnly ? L("Только чтение", "Read only") :
            _device.LiveIrqVectors.Count == 0 ? L("IRQ неизвестны", "IRQ unknown") : $"IRQ   × {_device.LiveIrqVectors.Count}";
        var statusColor = HasPendingChanges ? _theme.AccentSecondary : _isReadOnly || _device.LiveIrqVectors.Count == 0
            ? _theme.TextSecondary : color;
        int statusWidth = TextRenderer.MeasureText(status, _theme.FontBadge).Width + P(18);
        var statusBox = new Rectangle(right - statusWidth, P(22), statusWidth, P(26));
        DpiTheme.FillAndDrawRounded(g, statusBox, P(13), Color.FromArgb(18, statusColor), Color.FromArgb(140, statusColor), Math.Max(1f, _theme.Scale));
        TextRenderer.DrawText(g, status, _theme.FontBadge, statusBox, statusColor, flags | TextFormatFlags.HorizontalCenter);
        int left = innerLeft + P(54);
        int width = Math.Max(1, right - statusWidth - left - P(14));
        TextRenderer.DrawText(g, _device.FriendlyName, _theme.FontTitle, new Rectangle(left, P(12), width, P(26)), _theme.TextPrimary, flags);
        string kind = _device.NetworkDetails?.DriverModel.ToString() ?? _device.XhciDetails?.Origin switch
        {
            XhciControllerOrigin.ChipsetPch => L("Чипсет", "Chipset"),
            XhciControllerOrigin.CpuDirect => "CPU",
            _ when _device.GpuClass == GpuClass.Discrete => L("Дискретная", "Discrete"),
            _ when _device.GpuClass == GpuClass.Integrated => L("Встроенная", "Integrated"),
            _ => _device.XhciDetails?.Origin.ToString() ?? string.Empty
        };
        string category = FormatCategoryShort(_device.Category);
        int categoryW = Math.Min(width, TextRenderer.MeasureText(category, _theme.FontBadge).Width);
        TextRenderer.DrawText(g, category, _theme.FontBadge, new Rectangle(left, P(38), categoryW, P(20)), color, flags);
        string subtitle = string.IsNullOrEmpty(kind) ? string.Empty : "    /    " + kind;
        if (_device.MsiCapability != MsiCapability.None)
            subtitle += "    /    " + L("Поддержка ", "Supports ") + (_device.MsiCapability == MsiCapability.MsiX ? "MSI-X" : "MSI");
        if (!string.IsNullOrEmpty(_device.IrqEvidence))
            subtitle += "    /    " + _device.IrqEvidence;
        TextRenderer.DrawText(g, subtitle, _theme.FontSmall, new Rectangle(left + categoryW, P(38), width - categoryW, P(20)), _theme.TextMuted, flags);

        int swLabelX = _settingsWellRect.X + P(16);
        DrawSettingLabel(g, "MSI", swLabelX, _tglMsi);
        DrawSettingLabel(g, L("Лимит MSI", "MSI limit"), swLabelX, _cmbMsiLimit);
        DrawSettingLabel(g, L("Политика IRQ", "IRQ policy"), swLabelX, _cmbPolicy);
        DrawSettingLabel(g, L("Приоритет IRQ", "IRQ priority"), swLabelX, _cmbPriority);

        // 5. Visual Connected USB Peripherals Deck (Mice, Keyboards, Mics, Audio, Cameras grouped by speed!)
        if (_device.XhciDetails is not null && _usbDeckRect.Width > 0)
        {
            PaintUsbPeripheralsDeck(g);
        }

        // 6. Crisp Monospace Footer Strip (Mask + BDF + exact PNP Instance ID with intact '&'!)
        ulong curMask = _affinityGrid.AffinityMask;
        string maskHex = GetSelectedPolicy() == IrqPolicy.SpecifiedProcessors ? $"0x{curMask:X}" : L("Авто", "Auto");
        string bdf = _device.Location.Bus >= 0 ? _device.Location.FormatBdf() : "—";
        string footer = $"IRQ Mask: {maskHex}   •   {bdf}   •   PNP: {_device.InstanceId}";
        TextRenderer.DrawText(
            g, footer, _theme.FontMono, _footerRect, _theme.TextSecondary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
    }

    private void PaintUsbPeripheralsDeck(Graphics g)
    {
        if (_sortedUsbEndpoints.Count == 0)
        {
            bool isCpuDirect = _device.XhciDetails?.Origin == XhciControllerOrigin.CpuDirect;
            Color bannerColor = isCpuDirect ? _theme.AccentSecondary : _theme.TextSecondary;
            Color bannerBg = isCpuDirect ? Color.FromArgb(30, 24, 14) : _theme.BgInset;
            DpiTheme.FillAndDrawRounded(g, _usbDeckRect, _theme.Px(8), bannerBg, isCpuDirect ? _theme.AccentSecondary : _theme.BorderInset, 1f);

            string msg = L("На этом контроллере устройства не обнаружены.", "No devices detected on this controller.");
            var textRect = Rectangle.Inflate(_usbDeckRect, -_theme.Px(12), 0);
            TextRenderer.DrawText(g, msg, _theme.FontSmall, textRect, bannerColor,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
            return;
        }

        DpiTheme.FillAndDrawRounded(g, _usbDeckRect, _theme.Px(10), _theme.BgInset, _theme.BorderInset, 1f);

        string deckTitle = $"{L("Подключённые устройства", "Connected devices")}  ·  {_sortedUsbEndpoints.Count}";
        var hdrRect = new Rectangle(_usbDeckRect.X + _theme.Px(12), _usbDeckRect.Y + _theme.Px(4), _usbDeckRect.Width - _theme.Px(24), _theme.Px(20));
        TextRenderer.DrawText(g, deckTitle, _theme.FontBadge, hdrRect, _theme.TextSecondary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);

        foreach (var (ep, rect) in _usbPortCardRects)
        {
            Color border = ep.IsSpeedDowngraded ? _theme.StatusCritical : _theme.BorderSubtle;
            DpiTheme.FillAndDrawRounded(g, rect, _theme.Px(8), _theme.BgCard, border, 1f);

            int textLeft = rect.X + _theme.Px(12);
            var nameRect = new Rectangle(textLeft, rect.Y + _theme.Px(4), rect.Width - _theme.Px(24), _theme.Px(20));
            TextRenderer.DrawText(g, ep.DeviceName, _theme.FontBodyBold, nameRect, _theme.TextPrimary,
                TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
            string port = ep.PortNumber > 0 ? $"#{ep.PortNumber}" : "—";
            string role = _language == UiLanguage.Ru ? FormatUsbRoleTag(ep.Role) : ep.Role.ToString();
            string subLine = $"{role}  ·  {port}  ·  {FormatShortSpeed(ep.NegotiatedSpeed)}  ·  {ep.VidPid}";
            if (ep.LivePollingHz is > 0) subLine += $"  ·  {ep.LivePollingHz:0} Hz";
            var subRect = new Rectangle(textLeft, rect.Y + _theme.Px(25), rect.Width - _theme.Px(22), _theme.Px(18));
            TextRenderer.DrawText(g, subLine, _theme.FontMono, subRect, ep.IsSpeedDowngraded ? _theme.StatusWarn : _theme.TextSecondary,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
        }
    }

    private static string FormatUsbRoleTag(UsbDeviceRole role) => role switch
    {
        UsbDeviceRole.Mouse => "МЫШЬ",
        UsbDeviceRole.GamingDongle => "РЕСИВЕР",
        UsbDeviceRole.Keyboard => "КЛАВИАТУРА",
        UsbDeviceRole.Microphone => "МИКРОФОН",
        UsbDeviceRole.Audio => "АУДИО",
        UsbDeviceRole.AudioDuplex => "АУДИО ВХОД/ВЫХОД",
        UsbDeviceRole.GameController => "ГЕЙМПАД",
        UsbDeviceRole.Camera => "КАМЕРА",
        UsbDeviceRole.Bluetooth => "BLUETOOTH",
        UsbDeviceRole.Storage => "НАКОПИТЕЛЬ",
        UsbDeviceRole.Hub => "USB ХАБ",
        _ => "USB"
    };

    private void DrawSettingLabel(Graphics g, string text, int x, Control target)
    {
        var r = new Rectangle(x, target.Top, _theme.Px(108), target.Height);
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
            _affinityGrid.AffinityMask != InitialMask;

        Invalidate();
        if (HasPendingChanges != changed)
        {
            HasPendingChanges = changed;
            _btnRevert.Visible = changed;
            PerformCardLayout();
            PendingStateChanged?.Invoke(this, EventArgs.Empty);
        }
    }

    private int? GetSelectedMsiLimit()
    {
        int idx = _cmbMsiLimit.SelectedIndex;
        return idx >= 0 && idx < _msiLimitOptions.Length ? _msiLimitOptions[idx] : null;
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
}
