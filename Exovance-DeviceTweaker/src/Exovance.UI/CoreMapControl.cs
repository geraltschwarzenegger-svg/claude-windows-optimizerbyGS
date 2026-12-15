using System.Globalization;
using Exovance.Core;
using Exovance.Optimization;

namespace Exovance.UI;

/// <summary>
/// Single-HWND custom-painted Interactive Visual Core Map (PerMonitorV2, zero per-paint allocations).
/// Visualizes every logical CPU, P/Ring-E/LP-E tier, AMD CCD / V-Cache domain, assigned device tags,
/// and highlights CPU 0 pinning, direct collisions, and SMT physical-core sibling collisions.
/// </summary>
public sealed class CoreMapControl : Control
{
    private DpiTheme _theme;
    private CoreMapSnapshot? _snapshot;
    private readonly List<(CoreMapCellSummary Cell, Rectangle Bounds)> _rects = new();
    private int _selectedIndex = -1;
    private int _hoverIndex = -1;

    public event EventHandler<CoreMapCellSummary?>? SelectedCellChanged;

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

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        BackColor = theme.BgRoot;
        RecalculateLayout();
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
        RecalculateLayout();
    }

    public void RecalculateLayout()
    {
        _rects.Clear();
        if (_snapshot is null || _snapshot.Cells.Count == 0)
        {
            return;
        }

        int pad = _theme.Px(14);
        int gap = _theme.Px(8);
        int cellW = _theme.Px(146);
        int cellH = _theme.Px(74);
        int usableW = Math.Max(cellW, Width - (pad * 2));
        int cols = Math.Max(2, Math.Min(8, (usableW + gap) / (cellW + gap)));
        if (cols > 2 && (cols % 2) != 0 && _snapshot.Topology.HasSmt)
        {
            cols--;
        }

        int y = pad;
        var groupedByCcd = _snapshot.Cells
            .GroupBy(c => c.Cpu.CcdIndex)
            .OrderBy(g => g.Key)
            .ToList();

        foreach (var group in groupedByCcd)
        {
            // Reserve space for CCD header strip when multi-CCD or always show topology header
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

        int desiredH = Math.Max(_theme.Px(220), y + pad);
        if (Height != desiredH)
        {
            Height = desiredH;
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        base.OnPaint(e);
        var g = e.Graphics;
        g.Clear(_theme.BgRoot);

        if (_snapshot is null || _rects.Count == 0)
        {
            TextRenderer.DrawText(g, "No CPU topology loaded.", _theme.FontBody, ClientRectangle, _theme.TextMuted,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
            return;
        }

        // Draw CCD group headers
        var drawnCcds = new HashSet<int>();
        foreach (var (cell, rect) in _rects)
        {
            if (drawnCcds.Add(cell.Cpu.CcdIndex))
            {
                var ccdInfo = _snapshot.Topology.CcdDomains.FirstOrDefault(d => d.CcdIndex == cell.Cpu.CcdIndex);
                string header = ccdInfo is not null
                    ? $"CCD {ccdInfo.CcdIndex}  •  L3 {ccdInfo.L3CacheBytes / (1024 * 1024)} MB" +
                      (ccdInfo.IsVCache ? "  [3D V-CACHE]" : "") +
                      (ccdInfo.IsPreferredGamingCcd && _snapshot.Topology.CcdDomains.Count > 1 ? "  [GAMING CCD — KEEP CLEAN]" : "")
                    : $"CCD {cell.Cpu.CcdIndex}";

                var hRect = new Rectangle(_theme.Px(14), rect.Top - _theme.Px(24), Math.Max(_theme.Px(260), Width - _theme.Px(28)), _theme.Px(22));
                TextRenderer.DrawText(g, header, _theme.FontBodyBold, hRect,
                    ccdInfo?.IsVCache == true ? _theme.AccentPrimary : _theme.TextSecondary,
                    TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
            }
        }

        // Draw each logical CPU tile
        for (int i = 0; i < _rects.Count; i++)
        {
            var (cell, rect) = _rects[i];
            bool selected = i == _selectedIndex;
            bool hovered = i == _hoverIndex;

            var bg = cell.Assignments.Count > 0
                ? _theme.BrushBgCellSelected
                : hovered ? _theme.BrushBgCellHover : _theme.BrushBgCard;

            g.FillRectangle(bg, rect);

            // Border priority: Critical Collision (Red) > Warning (Amber) > Selected (Cyan) > Default
            if (cell.HasDirectCollision)
            {
                using var critPen = new Pen(_theme.StatusCritical, Math.Max(2f, 2f * _theme.Scale));
                g.DrawRectangle(critPen, rect);
            }
            else if (cell.HasAnyWarning)
            {
                using var warnPen = new Pen(_theme.StatusWarn, Math.Max(2f, 1.5f * _theme.Scale));
                g.DrawRectangle(warnPen, rect);
            }
            else
            {
                g.DrawRectangle(selected ? _theme.PenSelected : _theme.PenBorder, rect);
            }

            if (selected)
            {
                var focusRect = Rectangle.Inflate(rect, -_theme.Px(2), -_theme.Px(2));
                g.DrawRectangle(_theme.PenFocus, focusRect);
            }

            // Header line inside cell: "CPU 12  [P]  #6"
            string tierTag = cell.Cpu.Tier switch
            {
                CoreTier.Performance => "P",
                CoreTier.EfficiencyRing => "E",
                CoreTier.EfficiencyLowPower => "LP-E",
                _ => cell.Cpu.IsSmtSibling ? "SMT" : "Core"
            };
            string topText = $"CPU {cell.Cpu.IndexInGroup}  [{tierTag}]  #{cell.Cpu.PhysicalCoreId}";
            var topRect = new Rectangle(rect.Left + _theme.Px(6), rect.Top + _theme.Px(4), rect.Width - _theme.Px(12), _theme.Px(18));
            Color tierColor = cell.Cpu.Tier switch
            {
                CoreTier.Performance => _theme.TierPCore,
                CoreTier.EfficiencyRing => _theme.TierECore,
                CoreTier.EfficiencyLowPower => _theme.TierLpECore,
                _ => _theme.TextPrimary
            };
            TextRenderer.DrawText(g, topText, _theme.FontMono, topRect, tierColor, TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);

            // Middle line: Assigned devices summary or "Free (Game)"
            string midText;
            Color midColor;
            if (cell.Assignments.Count == 0)
            {
                midText = "No explicit affinity";
                midColor = _theme.TextMuted;
            }
            else
            {
                midText = string.Join(" + ", cell.Assignments.Select(FormatShortDeviceTag));
                midColor = cell.HasDirectCollision ? _theme.StatusCritical : _theme.TextPrimary;
            }

            var midRect = new Rectangle(rect.Left + _theme.Px(6), rect.Top + _theme.Px(25), rect.Width - _theme.Px(12), _theme.Px(22));
            TextRenderer.DrawText(g, midText, _theme.FontSmall, midRect, midColor,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);

            // Bottom line: CPPC or Warning badge
            string botText = cell.HasDirectCollision
                ? "COLLISION!"
                : cell.HasSmtSiblingCollision
                    ? "SMT SIBLING SHARE"
                    : cell.IsCore0Warning
                        ? "CORE 0 CONTENTION"
                        : cell.IsVCacheCcdContention
                            ? "V-CACHE CCD"
                            : cell.IsLpELatencyWarning
                                ? "LP-E LATENCY"
                                : cell.CompactShared ? "COMPACT · SHARED"
                                : cell.Cpu.CppcHighestPerformance is > 0
                                    ? $"CPPC {cell.Cpu.CppcHighestPerformance.Value}"
                                    : string.Empty;

            if (!string.IsNullOrEmpty(botText))
            {
                var botRect = new Rectangle(rect.Left + _theme.Px(6), rect.Bottom - _theme.Px(20), rect.Width - _theme.Px(12), _theme.Px(16));
                Color botColor = cell.HasDirectCollision
                    ? _theme.StatusCritical
                    : cell.HasAnyWarning ? _theme.StatusWarn : _theme.TextSecondary;
                TextRenderer.DrawText(g, botText, _theme.FontSmall, botRect, botColor,
                    TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
            }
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
            Invalidate();
        }
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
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
        }
    }

    protected override bool IsInputKey(Keys keyData) =>
        keyData is Keys.Left or Keys.Right or Keys.Up or Keys.Down or Keys.Home or Keys.End || base.IsInputKey(keyData);

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (_rects.Count == 0) return;

        int next = _selectedIndex;
        switch (e.KeyCode)
        {
            case Keys.Right: next = Math.Min(_rects.Count - 1, _selectedIndex + 1); break;
            case Keys.Left: next = Math.Max(0, _selectedIndex - 1); break;
            case Keys.Home: next = 0; break;
            case Keys.End: next = _rects.Count - 1; break;
            default: return;
        }

        SelectCell(next);
        e.Handled = true;
    }

    private void SelectCell(int index)
    {
        if (index < 0 || index >= _rects.Count) return;
        _selectedIndex = index;
        Invalidate();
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
            ? $"CPU {_owner._rects[_idx].Cell.Cpu.IndexInGroup} ({_owner._rects[_idx].Cell.Cpu.Tier}): {_owner._rects[_idx].Cell.Assignments.Count} devices"
            : "CPU";
        public override AccessibleRole Role => AccessibleRole.ListItem;
        public override Rectangle Bounds => _idx < _owner._rects.Count
            ? _owner.RectangleToScreen(_owner._rects[_idx].Bounds)
            : Rectangle.Empty;
        public override void DoDefaultAction() => _owner.SelectCell(_idx);
    }
}
