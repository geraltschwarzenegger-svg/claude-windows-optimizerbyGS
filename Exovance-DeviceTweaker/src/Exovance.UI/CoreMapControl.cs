using System.Globalization;
using Exovance.Core;
using Exovance.Optimization;

namespace Exovance.UI;

/// <summary>
/// Single-HWND custom-painted Interactive Visual Core Map 2.0 (PerMonitorV2, zero per-paint Pen allocations).
/// Supports all 8 views: Current IRQ Layout, Standard/Compact/Competitive Previews, Reserved CPU Sets (interactive),
/// DPC Distribution, ISR Distribution, and Combined View.
/// </summary>
public sealed class CoreMapControl : Control
{
    private DpiTheme _theme;
    private UiLanguage _language = UiLanguage.Ru;
    private CoreMapSnapshot? _snapshot;
    private readonly List<(CoreMapCellSummary Cell, Rectangle Bounds)> _rects = new();
    private readonly HashSet<int> _stagedReservedCpus = new();
    private bool _reservedEditEnabled;
    private bool _recalculating;
    private int _selectedIndex = -1;
    private int _hoverIndex = -1;
    private int _cols = 4;

    public event EventHandler<CoreMapCellSummary?>? SelectedCellChanged;
    public event EventHandler<int>? ReservedCpuToggled;

    private string L(string ru, string en) => _language == UiLanguage.Ru ? ru : en;

    public CoreMapControl(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.Selectable |
            ControlStyles.ResizeRedraw,
            true);
        TabStop = true;
        BackColor = theme.BgRoot;
        AccessibleName = "Interactive CPU Core Map";
        AccessibleRole = AccessibleRole.Grouping;
    }

    public void SetLanguage(UiLanguage language)
    {
        _language = language;
        Invalidate();
    }

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        BackColor = theme.BgRoot;
        RecalculateLayout();
        Invalidate();
    }

    public void SetReservedEditState(bool editEnabled, IEnumerable<int> stagedGlobalCpus)
    {
        _reservedEditEnabled = editEnabled;
        _stagedReservedCpus.Clear();
        foreach (int cpu in stagedGlobalCpus) _stagedReservedCpus.Add(cpu);
        Invalidate();
    }

    public void BindSnapshot(CoreMapSnapshot snapshot)
    {
        _snapshot = snapshot ?? throw new ArgumentNullException(nameof(snapshot));
        _selectedIndex = snapshot.Cells.Count > 0 ? Math.Clamp(_selectedIndex, 0, snapshot.Cells.Count - 1) : -1;
        RecalculateLayout();
        Invalidate();
        SelectedCellChanged?.Invoke(this, _selectedIndex >= 0 ? _snapshot.Cells[_selectedIndex] : null);
    }

    protected override void OnResize(EventArgs e)
    {
        base.OnResize(e);
        if (!_recalculating)
        {
            RecalculateLayout();
        }
    }

    public void RecalculateLayout()
    {
        if (_recalculating) return;
        _recalculating = true;
        try
        {
            _rects.Clear();
            if (_snapshot is null || _snapshot.Cells.Count == 0)
            {
                return;
            }

            bool tallCard = _snapshot.ViewMode is CoreMapViewMode.CombinedView
                or CoreMapViewMode.DpcDistribution
                or CoreMapViewMode.IsrDistribution
                or CoreMapViewMode.ReservedCpuSets;

            int pad = _theme.Px(14);
            int gap = _theme.Px(10);
            int cellW = _theme.Px(tallCard ? 186 : 168);
            int cellH = _theme.Px(tallCard ? 112 : 84);
            int usableW = Math.Max(cellW, Width - (pad * 2));
            int cols = Math.Max(2, Math.Min(8, (usableW + gap) / (cellW + gap)));
            if (cols > 2 && (cols % 2) != 0 && _snapshot.Topology.HasSmt)
            {
                cols--;
            }
            _cols = cols;

            int y = pad;
            var grouped = _snapshot.Cells
                .GroupBy(c => (c.Cpu.Group, c.Cpu.CcdIndex))
                .OrderBy(g => g.Key.Group)
                .ThenBy(g => g.Key.CcdIndex)
                .ToList();

            foreach (var group in grouped)
            {
                y += _theme.Px(26);
                var list = group.ToList();
                for (int i = 0; i < list.Count; i++)
                {
                    int col = i % cols;
                    int row = i / cols;
                    int x = pad + (col * (cellW + gap));
                    int cy = y + (row * (cellH + gap));
                    _rects.Add((list[i], new Rectangle(x, cy, cellW, cellH)));
                }

                int rows = (int)Math.Ceiling(list.Count / (double)cols);
                y += (rows * (cellH + gap)) + _theme.Px(12);
            }

            int desiredH = Math.Max(_theme.Px(240), y + pad);
            if (Height != desiredH)
            {
                Height = desiredH;
            }
        }
        finally
        {
            _recalculating = false;
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        base.OnPaint(e);
        var g = e.Graphics;
        g.Clear(_theme.BgRoot);

        if (_snapshot is null || _rects.Count == 0)
        {
            TextRenderer.DrawText(g, L("Топология CPU не загружена.", "No CPU topology loaded."), _theme.FontBody, ClientRectangle, _theme.TextMuted,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
            return;
        }

        var mode = _snapshot.ViewMode;

        // Precompute telemetry scale for DPC/ISR heatbars
        double maxDpcP99 = 1.0;
        double maxIsrP99 = 1.0;
        foreach (var cell in _snapshot.Cells)
        {
            if (cell.Telemetry is { } t)
            {
                if (t.Dpc.P99Us is double dp && dp > maxDpcP99) maxDpcP99 = dp;
                if (t.Isr.P99Us is double ip && ip > maxIsrP99) maxIsrP99 = ip;
            }
        }

        // Draw group / CCD headers
        var drawnGroups = new HashSet<(int Group, int Ccd)>();
        foreach (var (cell, rect) in _rects)
        {
            var gKey = (cell.Cpu.Group, cell.Cpu.CcdIndex);
            if (drawnGroups.Add(gKey))
            {
                var ccdInfo = _snapshot.Topology.CcdDomains.FirstOrDefault(d => d.CcdIndex == cell.Cpu.CcdIndex);
                string l3Part = ccdInfo is { L3CacheBytes: > 0 }
                    ? $"  •  L3 {ccdInfo.L3CacheBytes / (1024 * 1024)} MB"
                    : "";
                string groupPart = _snapshot.Topology.IsMultiGroup ? $"Group {cell.Cpu.Group}  •  " : "";
                string header = $"{groupPart}CCD {cell.Cpu.CcdIndex}{l3Part}" +
                    (ccdInfo?.IsVCache == true ? "  [3D V-CACHE]" : "") +
                    (ccdInfo?.IsPreferredGamingCcd == true && _snapshot.Topology.CcdDomains.Count > 1
                        ? L("  [ИГРОВОЙ CCD]", "  [GAMING CCD — KEEP CLEAN]")
                        : "");

                var hRect = new Rectangle(_theme.Px(14), rect.Top - _theme.Px(24), Math.Max(_theme.Px(260), Width - _theme.Px(28)), _theme.Px(22));
                TextRenderer.DrawText(g, header, _theme.FontBodyBold, hRect,
                    ccdInfo?.IsVCache == true ? _theme.AccentPrimary : _theme.TextSecondary,
                    TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
            }
        }

        const TextFormatFlags lineFlags = TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine;
        const TextFormatFlags rightFlags = TextFormatFlags.Right | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine;

        for (int i = 0; i < _rects.Count; i++)
        {
            var (cell, rect) = _rects[i];
            bool selected = i == _selectedIndex;
            bool hovered = i == _hoverIndex;
            bool isReservedVisual = mode == CoreMapViewMode.ReservedCpuSets
                ? _stagedReservedCpus.Contains(cell.Cpu.GlobalIndex)
                : cell.IsReservedInRegistry;

            // Background brush (zero allocations)
            Brush bg = isReservedVisual && mode is CoreMapViewMode.ReservedCpuSets or CoreMapViewMode.CombinedView
                ? _theme.BrushBgReserved
                : cell.Assignments.Count > 0 && mode is not (CoreMapViewMode.DpcDistribution or CoreMapViewMode.IsrDistribution or CoreMapViewMode.ReservedCpuSets)
                    ? _theme.BrushBgCellSelected
                    : hovered ? _theme.BrushBgCellHover : _theme.BrushBgCard;

            g.FillRectangle(bg, rect);

            // Top category/reserved accent strip (2px)
            Color stripColor = isReservedVisual && mode == CoreMapViewMode.ReservedCpuSets
                ? _theme.ReservedCpu
                : cell.HasDirectCollision
                    ? _theme.StatusCritical
                    : cell.Assignments.Count > 0
                        ? DpiTheme.DeviceAccent(cell.Assignments[0].Category)
                        : isReservedVisual
                            ? _theme.ReservedCpu
                            : Color.Empty;
            if (stripColor != Color.Empty)
            {
                using var stripBrush = new SolidBrush(stripColor);
                g.FillRectangle(stripBrush, rect.Left, rect.Top, rect.Width, Math.Max(2, _theme.Px(2)));
            }

            // Border priority (cached Pens — zero allocations!)
            Pen borderPen = cell.HasDirectCollision && mode != CoreMapViewMode.ReservedCpuSets
                ? _theme.PenCritical
                : cell.HasAnyWarning && mode != CoreMapViewMode.ReservedCpuSets
                    ? _theme.PenWarn
                    : isReservedVisual
                        ? _theme.PenReserved
                        : selected ? _theme.PenSelected : _theme.PenBorder;
            g.DrawRectangle(borderPen, rect);

            if (selected)
            {
                var focusRect = Rectangle.Inflate(rect, -_theme.Px(2), -_theme.Px(2));
                g.DrawRectangle(_theme.PenFocus, focusRect);
            }

            int lx = rect.Left + _theme.Px(7);
            int lw = rect.Width - _theme.Px(14);

            // Row 1: "CPU 2" left, "CORE #1" right
            var row1 = new Rectangle(lx, rect.Top + _theme.Px(4), lw, _theme.Px(17));
            string cpuLabel = _snapshot.Topology.IsMultiGroup
                ? $"G{cell.Cpu.Group}:CPU {cell.Cpu.IndexInGroup}"
                : $"CPU {cell.Cpu.IndexInGroup}";
            TextRenderer.DrawText(g, cpuLabel, _theme.FontMonoBold, row1, _theme.TextPrimary, lineFlags);
            TextRenderer.DrawText(g, $"CORE #{cell.Cpu.PhysicalCoreId}", _theme.FontSmall, row1, _theme.TextMuted, rightFlags);

            // Row 2: Tier ("P-Core" / "E-Core" / "LP-E" / "SMT") + CPPC star/rating
            string tierLabel = cell.Cpu.Tier switch
            {
                CoreTier.Performance => "P-Core",
                CoreTier.EfficiencyRing => "E-Core",
                CoreTier.EfficiencyLowPower => "LP-E",
                _ => cell.Cpu.IsSmtSibling ? "SMT" : "Core"
            };
            Color tierColor = cell.Cpu.Tier switch
            {
                CoreTier.Performance => _theme.TierPCore,
                CoreTier.EfficiencyRing => _theme.TierECore,
                CoreTier.EfficiencyLowPower => _theme.TierLpECore,
                _ => _theme.TextSecondary
            };
            var row2 = new Rectangle(lx, rect.Top + _theme.Px(21), lw, _theme.Px(16));
            TextRenderer.DrawText(g, tierLabel, _theme.FontSmall, row2, tierColor, lineFlags);
            string rightMeta = isReservedVisual
                ? L("РЕЗЕРВ", "RESERVED")
                : cell.Cpu.CppcHighestPerformance is > 0
                    ? $"★ {cell.Cpu.CppcHighestPerformance.Value}"
                    : (cell.Cpu.IsParked ? "PARKED" : "");
            if (!string.IsNullOrEmpty(rightMeta))
            {
                TextRenderer.DrawText(g, rightMeta, _theme.FontSmall, row2,
                    isReservedVisual ? _theme.ReservedCpu : _theme.AccentSecondary, rightFlags);
            }

            // Mode-specific body rendering
            if (mode == CoreMapViewMode.ReservedCpuSets)
            {
                PaintReservedBody(g, cell, rect, lx, lw, isReservedVisual, lineFlags);
            }
            else if (mode == CoreMapViewMode.DpcDistribution)
            {
                PaintTelemetryBody(g, cell, rect, lx, lw, isDpc: true, maxDpcP99, lineFlags, rightFlags);
            }
            else if (mode == CoreMapViewMode.IsrDistribution)
            {
                PaintTelemetryBody(g, cell, rect, lx, lw, isDpc: false, maxIsrP99, lineFlags, rightFlags);
            }
            else if (mode == CoreMapViewMode.CombinedView)
            {
                PaintCombinedBody(g, cell, rect, lx, lw, isReservedVisual, lineFlags, rightFlags);
            }
            else
            {
                PaintIrqBody(g, cell, rect, lx, lw, lineFlags);
            }
        }
    }

    private void PaintIrqBody(Graphics g, CoreMapCellSummary cell, Rectangle rect, int lx, int lw, TextFormatFlags lineFlags)
    {
        var midRect = new Rectangle(lx, rect.Top + _theme.Px(40), lw, _theme.Px(19));
        if (cell.Assignments.Count == 0)
        {
            TextRenderer.DrawText(g, L("Свободно (Windows)", "No explicit affinity"), _theme.FontSmall, midRect, _theme.TextMuted, lineFlags);
        }
        else
        {
            string midText = string.Join(" + ", cell.Assignments.Select(FormatShortDeviceTag));
            Color midColor = cell.HasDirectCollision
                ? _theme.StatusCritical
                : DpiTheme.DeviceAccent(cell.Assignments[0].Category);
            TextRenderer.DrawText(g, midText, _theme.FontBodyBold, midRect, midColor, lineFlags);
        }

        PaintStatusFooter(g, cell, rect, lx, lw, lineFlags);
    }

    private void PaintReservedBody(Graphics g, CoreMapCellSummary cell, Rectangle rect, int lx, int lw, bool stagedReserved, TextFormatFlags lineFlags)
    {
        string stateText = stagedReserved
            ? (_reservedEditEnabled ? L("[✓] Зарезервирован", "[✓] Reserved") : L("Зарезервирован (реестр)", "Reserved (registry)"))
            : (_reservedEditEnabled ? L("[ ] Доступен ОС", "[ ] OS Scheduled") : L("Обычный (ОС)", "Normal (OS)"));

        var r1 = new Rectangle(lx, rect.Top + _theme.Px(42), lw, _theme.Px(19));
        TextRenderer.DrawText(g, stateText, _theme.FontBodyBold, r1,
            stagedReserved ? _theme.ReservedCpu : _theme.TextSecondary, lineFlags);

        string apiStr = cell.Cpu.CpuSetId == 0 ? "API: N/A" : cell.Cpu.IsRealTime
            ? "API: RealTime"
            : cell.Cpu.IsAllocated
                ? "API: Allocated"
                : cell.Cpu.IsParked
                    ? "API: Parked"
                    : "API: Normal";
        var r2 = new Rectangle(lx, rect.Top + _theme.Px(64), lw, _theme.Px(17));
        TextRenderer.DrawText(g, apiStr, _theme.FontSmall, r2, _theme.TextMuted, lineFlags);

        string smt = cell.Cpu.SmtPartnerGlobalIndex.HasValue
            ? $"SMT: CPU {cell.Cpu.SmtPartnerGlobalIndex.Value}"
            : L("Без SMT", "No SMT");
        if (cell.HasReservedIrqOverlap) smt = L("⚠ IRQ на резерве", "⚠ IRQ overlap");
        var r3 = new Rectangle(lx, rect.Bottom - _theme.Px(22), lw, _theme.Px(17));
        TextRenderer.DrawText(g, smt, _theme.FontSmall, r3, cell.HasReservedIrqOverlap ? _theme.StatusWarn : _theme.TextMuted, lineFlags);
    }

    private void PaintTelemetryBody(
        Graphics g, CoreMapCellSummary cell, Rectangle rect, int lx, int lw,
        bool isDpc, double maxScale, TextFormatFlags lineFlags, TextFormatFlags rightFlags)
    {
        var metric = isDpc ? cell.Telemetry?.Dpc : cell.Telemetry?.Isr;
        string kind = isDpc ? "DPC" : "ISR";

        var r1 = new Rectangle(lx, rect.Top + _theme.Px(41), lw, _theme.Px(18));
        if (metric is null || metric.Count == 0)
        {
            TextRenderer.DrawText(g, $"{kind}: N/A", _theme.FontSmall, r1, _theme.TextMuted, lineFlags);
            var rEmpty = new Rectangle(lx, rect.Bottom - _theme.Px(22), lw, _theme.Px(17));
            TextRenderer.DrawText(g, L("Запустите ETW (10 с)", "Run 10s ETW capture"), _theme.FontSmall, rEmpty, _theme.TextMuted, lineFlags);
            return;
        }

        string p99Str = metric.P99Us.HasValue ? $"{(metric.IsApproximate ? "~" : "")}{metric.P99Us.Value:F2} µs" : "N/A";
        string maxStr = metric.MaxUs.HasValue ? $"{metric.MaxUs.Value:F1} µs" : "N/A";
        TextRenderer.DrawText(g, $"{kind} P99", _theme.FontSmall, r1, _theme.TextSecondary, lineFlags);
        TextRenderer.DrawText(g, p99Str, _theme.FontMonoBold, r1, isDpc ? _theme.AccentSecondary : _theme.AccentPrimary, rightFlags);

        // Heatbar
        int barY = rect.Top + _theme.Px(62);
        int barH = Math.Max(4, _theme.Px(6));
        g.FillRectangle(_theme.BrushBgInset, lx, barY, lw, barH);
        double ratio = Math.Clamp((metric.P99Us ?? 0) / Math.Max(1.0, maxScale), 0.04, 1.0);
        Color barColor = (metric.P99Us ?? 0) >= 500
            ? _theme.StatusCritical
            : (metric.P99Us ?? 0) >= 150
                ? _theme.StatusWarn
                : isDpc ? _theme.AccentSecondary : _theme.AccentPrimary;
        using (var barBrush = new SolidBrush(barColor))
        {
            g.FillRectangle(barBrush, lx, barY, Math.Max(2, (int)Math.Round(lw * ratio)), barH);
        }

        var r2 = new Rectangle(lx, rect.Top + _theme.Px(73), lw, _theme.Px(16));
        TextRenderer.DrawText(g, $"Max {maxStr}", _theme.FontSmall, r2, _theme.TextSecondary, lineFlags);
        TextRenderer.DrawText(g, $"{metric.Count:N0}", _theme.FontSmall, r2, _theme.TextMuted, rightFlags);

        var r3 = new Rectangle(lx, rect.Bottom - _theme.Px(20), lw, _theme.Px(16));
        string devHint = cell.Assignments.Count > 0 ? string.Join("+", cell.Assignments.Select(FormatShortDeviceTag)) : L("Нет IRQ-маски", "No pinned IRQ");
        TextRenderer.DrawText(g, devHint, _theme.FontSmall, r3, _theme.TextMuted, lineFlags);
    }

    private void PaintCombinedBody(
        Graphics g, CoreMapCellSummary cell, Rectangle rect, int lx, int lw,
        bool isReserved, TextFormatFlags lineFlags, TextFormatFlags rightFlags)
    {
        var rDev = new Rectangle(lx, rect.Top + _theme.Px(39), lw, _theme.Px(18));
        if (cell.Assignments.Count > 0)
        {
            string devText = string.Join(" + ", cell.Assignments.Select(FormatShortDeviceTag));
            TextRenderer.DrawText(g, devText, _theme.FontBodyBold, rDev,
                cell.HasDirectCollision ? _theme.StatusCritical : DpiTheme.DeviceAccent(cell.Assignments[0].Category), lineFlags);
        }
        else
        {
            TextRenderer.DrawText(g, isReserved ? L("Зарезервирован", "Reserved") : L("Свободно", "Unpinned"), _theme.FontSmall, rDev,
                isReserved ? _theme.ReservedCpu : _theme.TextMuted, lineFlags);
        }

        var dpcP99 = cell.Telemetry?.Dpc.P99Us;
        var isrP99 = cell.Telemetry?.Isr.P99Us;
        long totalEvents = (cell.Telemetry?.Dpc.Count ?? 0) + (cell.Telemetry?.Isr.Count ?? 0);

        var rDpc = new Rectangle(lx, rect.Top + _theme.Px(59), lw, _theme.Px(16));
        TextRenderer.DrawText(g, "DPC P99", _theme.FontSmall, rDpc, _theme.TextMuted, lineFlags);
        TextRenderer.DrawText(g, dpcP99.HasValue ? $"{(cell.Telemetry?.Dpc.IsApproximate == true ? "~" : "")}{dpcP99.Value:F2} µs" : "N/A", _theme.FontMono, rDpc,
            dpcP99.HasValue ? _theme.AccentSecondary : _theme.TextMuted, rightFlags);

        var rIsr = new Rectangle(lx, rect.Top + _theme.Px(75), lw, _theme.Px(16));
        TextRenderer.DrawText(g, "ISR P99", _theme.FontSmall, rIsr, _theme.TextMuted, lineFlags);
        TextRenderer.DrawText(g, isrP99.HasValue ? $"{(cell.Telemetry?.Isr.IsApproximate == true ? "~" : "")}{isrP99.Value:F2} µs" : "N/A", _theme.FontMono, rIsr,
            isrP99.HasValue ? _theme.AccentPrimary : _theme.TextMuted, rightFlags);

        var rBot = new Rectangle(lx, rect.Bottom - _theme.Px(19), lw, _theme.Px(16));
        string smtTxt = cell.Cpu.SmtPartnerGlobalIndex.HasValue ? $"SMT CPU {cell.Cpu.SmtPartnerGlobalIndex.Value}" : "SMT —";
        string evTxt = totalEvents > 0 ? $"{totalEvents:N0} ev" : smtTxt;
        string botLeft = cell.HasDirectCollision ? "COLLISION!"
            : cell.HasReservedIrqOverlap ? "IRQ+RES"
            : cell.HasSmtSiblingCollision ? "SMT SHARE"
            : cell.IsCore0Warning ? "CORE 0"
            : cell.IsVCacheCcdContention ? "V-CACHE"
            : cell.CompactShared ? "COMPACT"
            : smtTxt;
        Color botColor = cell.HasDirectCollision ? _theme.StatusCritical
            : cell.HasAnyWarning ? _theme.StatusWarn : _theme.TextMuted;
        TextRenderer.DrawText(g, botLeft, _theme.FontSmall, rBot, botColor, lineFlags);
        if (totalEvents > 0)
        {
            TextRenderer.DrawText(g, evTxt, _theme.FontSmall, rBot, _theme.TextMuted, rightFlags);
        }
    }

    private void PaintStatusFooter(Graphics g, CoreMapCellSummary cell, Rectangle rect, int lx, int lw, TextFormatFlags lineFlags)
    {
        string botText = cell.HasDirectCollision
            ? L("КОЛЛИЗИЯ!", "COLLISION!")
            : cell.HasReservedIrqOverlap
                ? L("IRQ НА РЕЗЕРВЕ", "IRQ ON RESERVED")
                : cell.HasSmtSiblingCollision
                    ? L("SMT-СОСЕД ЗАНЯТ", "SMT SIBLING SHARE")
                    : cell.IsCore0Warning
                        ? L("НАГРУЗКА CPU 0", "CORE 0 CONTENTION")
                        : cell.IsVCacheCcdContention
                            ? "V-CACHE CCD"
                            : cell.IsLpELatencyWarning
                                ? "LP-E LATENCY"
                                : cell.CompactShared
                                    ? "COMPACT · SHARED"
                                    : cell.Cpu.SmtPartnerGlobalIndex.HasValue
                                        ? $"SMT: CPU {cell.Cpu.SmtPartnerGlobalIndex.Value}"
                                        : string.Empty;

        if (!string.IsNullOrEmpty(botText))
        {
            var botRect = new Rectangle(lx, rect.Bottom - _theme.Px(20), lw, _theme.Px(16));
            Color botColor = cell.HasDirectCollision
                ? _theme.StatusCritical
                : cell.HasAnyWarning ? _theme.StatusWarn : _theme.TextMuted;
            TextRenderer.DrawText(g, botText, _theme.FontSmall, botRect, botColor, lineFlags);
        }
    }

    private static string FormatShortDeviceTag(CoreMapDeviceAssignment a) => (a.Category switch
    {
        DeviceCategory.Gpu => "GPU",
        DeviceCategory.UsbXhci => "xHCI",
        DeviceCategory.Network => "NIC",
        DeviceCategory.Audio => "Audio",
        DeviceCategory.Storage => "Disk",
        _ => a.FriendlyName
    }) + (a.Priority == IrqPriority.High ? " ★" : "");

    protected override void OnMouseMove(MouseEventArgs e)
    {
        base.OnMouseMove(e);
        int hit = HitTest(e.Location);
        if (hit != _hoverIndex)
        {
            _hoverIndex = hit;
            Cursor = hit >= 0 && _snapshot?.ViewMode == CoreMapViewMode.ReservedCpuSets && _reservedEditEnabled
                ? Cursors.Hand
                : Cursors.Default;
            Invalidate();
        }
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
        Cursor = Cursors.Default;
        if (_hoverIndex != -1)
        {
            _hoverIndex = -1;
            Invalidate();
        }
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        Focus();
        int hit = HitTest(e.Location);
        if (hit >= 0)
        {
            SelectCell(hit);
            if (e.Button == MouseButtons.Left &&
                _snapshot?.ViewMode == CoreMapViewMode.ReservedCpuSets &&
                _reservedEditEnabled)
            {
                ReservedCpuToggled?.Invoke(this, _rects[hit].Cell.Cpu.GlobalIndex);
            }
        }
    }

    protected override bool IsInputKey(Keys keyData) =>
        keyData is Keys.Left or Keys.Right or Keys.Up or Keys.Down or Keys.Home or Keys.End or Keys.Space or Keys.Enter
        || base.IsInputKey(keyData);

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (_rects.Count == 0) return;

        int cur = _selectedIndex < 0 ? 0 : _selectedIndex;
        int next = cur;
        switch (e.KeyCode)
        {
            case Keys.Right:
                next = Math.Min(_rects.Count - 1, cur + 1);
                break;
            case Keys.Left:
                next = Math.Max(0, cur - 1);
                break;
            case Keys.Down:
                next = FindVerticalNeighbor(cur, down: true);
                break;
            case Keys.Up:
                next = FindVerticalNeighbor(cur, down: false);
                break;
            case Keys.Home:
                next = 0;
                break;
            case Keys.End:
                next = _rects.Count - 1;
                break;
            case Keys.Space:
            case Keys.Enter:
                if (_snapshot?.ViewMode == CoreMapViewMode.ReservedCpuSets && _reservedEditEnabled)
                {
                    ReservedCpuToggled?.Invoke(this, _rects[cur].Cell.Cpu.GlobalIndex);
                    e.Handled = true;
                }
                return;
            default:
                return;
        }

        SelectCell(next);
        e.Handled = true;
    }

    private int FindVerticalNeighbor(int currentIndex, bool down)
    {
        var curRect = _rects[currentIndex].Bounds;
        int curCenterX = curRect.Left + (curRect.Width / 2);
        int bestIdx = currentIndex;
        int bestScore = int.MaxValue;

        for (int i = 0; i < _rects.Count; i++)
        {
            if (i == currentIndex) continue;
            var r = _rects[i].Bounds;
            int dy = down ? r.Top - curRect.Top : curRect.Top - r.Top;
            if (dy <= 0) continue;
            int dx = Math.Abs((r.Left + (r.Width / 2)) - curCenterX);
            int score = (dy * 4) + dx;
            if (score < bestScore)
            {
                bestScore = score;
                bestIdx = i;
            }
        }

        if (bestIdx == currentIndex)
        {
            bestIdx = down ? Math.Min(_rects.Count - 1, currentIndex + _cols) : Math.Max(0, currentIndex - _cols);
        }
        return bestIdx;
    }

    private void SelectCell(int index)
    {
        if (index < 0 || index >= _rects.Count) return;
        _selectedIndex = index;
        Invalidate();
        if (Parent is ScrollableControl host)
        {
            var r = _rects[index].Bounds;
            int scrollY = -host.AutoScrollPosition.Y;
            if (r.Top < scrollY)
            {
                host.AutoScrollPosition = new Point(0, r.Top);
            }
            else if (r.Bottom > scrollY + host.ClientSize.Height)
            {
                host.AutoScrollPosition = new Point(0, Math.Max(0, r.Bottom - host.ClientSize.Height));
            }
        }
        SelectedCellChanged?.Invoke(this, _rects[index].Cell);
    }

    private int HitTest(Point pt)
    {
        for (int i = 0; i < _rects.Count; i++)
        {
            if (_rects[i].Bounds.Contains(pt)) return i;
        }
        return -1;
    }

    protected override AccessibleObject CreateAccessibilityInstance() => new CoreMapAccessibleObject(this);

    private sealed class CoreMapAccessibleObject : ControlAccessibleObject
    {
        private readonly CoreMapControl _owner;
        public CoreMapAccessibleObject(CoreMapControl owner) : base(owner) => _owner = owner;
        public override int GetChildCount() => _owner._rects.Count;
        public override AccessibleObject? GetChild(int index) =>
            index >= 0 && index < _owner._rects.Count ? new CoreTileAccessibleObject(_owner, index) : null;
    }

    private sealed class CoreTileAccessibleObject : AccessibleObject
    {
        private readonly CoreMapControl _owner;
        private readonly int _idx;
        public CoreTileAccessibleObject(CoreMapControl owner, int idx) { _owner = owner; _idx = idx; }
        public override string Name => _idx < _owner._rects.Count
            ? $"CPU {_owner._rects[_idx].Cell.Cpu.GlobalIndex} ({_owner._rects[_idx].Cell.Cpu.Tier}): {_owner._rects[_idx].Cell.Assignments.Count} devices"
            : "CPU";
        public override AccessibleRole Role => AccessibleRole.ListItem;
        public override Rectangle Bounds => _idx < _owner._rects.Count
            ? _owner.RectangleToScreen(_owner._rects[_idx].Bounds)
            : Rectangle.Empty;
        public override void DoDefaultAction() => _owner.SelectCell(_idx);
    }
}
