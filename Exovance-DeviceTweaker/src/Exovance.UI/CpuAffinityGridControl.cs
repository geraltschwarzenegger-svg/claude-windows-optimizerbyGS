using System.ComponentModel;
using System.Globalization;
using Exovance.Core;

namespace Exovance.UI;

/// <summary>
/// Single-HWND custom-painted Physical-Core Pod CPU affinity selector.
/// Renders rounded physical-core pods (#0, #1, ...) with glowing emerald checkboxes,
/// P/E/LP-E tier accents, DPI-scaled focus rings, and full UIA AccessibleObject support.
/// </summary>
public sealed class CpuAffinityGridControl : Control
{
    private DpiTheme _theme;
    private IReadOnlyList<LogicalCpuInfo> _cpus = Array.Empty<LogicalCpuInfo>();
    private CpuGridLayoutResult _layout = new(1, 0, 84, 25, 100, 40, Array.Empty<CpuCellLayout>(), Array.Empty<PhysicalCorePodLayout>());
    private ulong _mask;
    private int _focusedIndex;
    private int _hoverIndex = -1;

    public event EventHandler<ulong>? MaskChanged;

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public ulong AffinityMask
    {
        get => _mask;
        set
        {
            if (_mask != value)
            {
                _mask = value;
                Invalidate();
                MaskChanged?.Invoke(this, _mask);
            }
        }
    }

    public CpuAffinityGridControl(DpiTheme theme)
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
        BackColor = theme.BgInset;
        AccessibleName = "CPU Affinity Grid";
        AccessibleRole = AccessibleRole.Grouping;
    }

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        BackColor = theme.BgInset;
        RecalculateLayout();
        Invalidate();
    }

    public void BindTopology(IReadOnlyList<LogicalCpuInfo> group0Cpus, ulong initialMask)
    {
        _cpus = group0Cpus ?? Array.Empty<LogicalCpuInfo>();
        _mask = initialMask;
        _focusedIndex = Math.Clamp(_focusedIndex, 0, Math.Max(0, _cpus.Count - 1));
        RecalculateLayout();
        Invalidate();
    }

    protected override void OnResize(EventArgs e)
    {
        base.OnResize(e);
        RecalculateLayout();
    }

    public int PreferredCompactWidth => Math.Max(_theme.Px(220), _layout.TotalWidth);

    public void RecalculateLayout()
    {
        var sampleSize = TextRenderer.MeasureText("CPU 63 LP", _theme.FontMonoBold);
        // Strictly 2 vertical pod columns inside device cards — compact vertical layout, zero giant horizontal sprawl!
        _layout = CpuAffinityGridLayoutEngine.Compute(
            _cpus,
            _theme.Px(370),
            _theme.Dpi,
            sampleSize.Width,
            sampleSize.Height,
            maxColumns: 2);

        if (Width != _layout.TotalWidth)
        {
            Width = Math.Max(_theme.Px(220), _layout.TotalWidth);
        }

        if (Height != _layout.TotalHeight)
        {
            Height = Math.Max(_theme.Px(48), _layout.TotalHeight);
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgInset);

        // Outer rounded inset well border
        var outerWell = new Rectangle(0, 0, Width - 1, Height - 1);
        DpiTheme.FillAndDrawRounded(g, outerWell, _theme.Px(9), _theme.BgInset, _theme.BorderInset, Math.Max(1f, _theme.Scale));

        // 1. Draw Physical Core Pod frames (#0, #1, ...)
        foreach (var pod in _layout.Pods)
        {
            Color podBorder = pod.Tier switch
            {
                CoreTier.EfficiencyRing => Color.FromArgb(44, 38, 72),
                CoreTier.EfficiencyLowPower => Color.FromArgb(68, 34, 58),
                _ => _theme.BorderSubtle
            };
            DpiTheme.FillAndDrawRounded(g, pod.Bounds, _theme.Px(7), Color.FromArgb(13, 19, 30), podBorder, 1f);

            // Draw subtle "#0" physical core number on right edge of pod when space permits
            int tagW = _theme.Px(22);
            if (pod.Bounds.Width > _layout.CellWidth + tagW)
            {
                var tagRect = new Rectangle(pod.Bounds.Right - tagW - _theme.Px(2), pod.Bounds.Y, tagW, pod.Bounds.Height);
                TextRenderer.DrawText(
                    g,
                    $"#{pod.PhysicalCoreId}",
                    _theme.FontSmall,
                    tagRect,
                    _theme.TextMuted,
                    TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
            }
        }

        // 2. Draw individual Logical CPU slots inside pods
        for (int i = 0; i < _layout.Cells.Count; i++)
        {
            var cell = _layout.Cells[i];
            bool selected = cell.IndexInGroup is >= 0 and < 64 && (_mask & (1UL << cell.IndexInGroup)) != 0;
            bool hovered = Enabled && i == _hoverIndex;
            bool focused = Focused && i == _focusedIndex;

            Color slotFill = selected
                ? _theme.BgSelectedStrong
                : hovered ? _theme.BgControlHover : Color.FromArgb(18, 26, 40);

            Color slotBorder = selected
                ? _theme.AccentPrimary
                : hovered ? _theme.BorderHover : Color.FromArgb(30, 42, 62);

            DpiTheme.FillAndDrawRounded(g, cell.Bounds, _theme.Px(5), slotFill, slotBorder, selected ? Math.Max(1.4f, 1.3f * _theme.Scale) : 1f);

            if (focused)
            {
                var focusRect = Rectangle.Inflate(cell.Bounds, -_theme.Px(2), -_theme.Px(2));
                DpiTheme.FillAndDrawRounded(g, focusRect, _theme.Px(4), Color.Transparent, _theme.AccentPrimary, Math.Max(1.5f, _theme.Scale));
            }

            // Mini rounded indicator box on left of slot
            int boxSize = _theme.Px(11);
            int boxX = cell.Bounds.X + _theme.Px(7);
            int boxY = cell.Bounds.Y + ((cell.Bounds.Height - boxSize) / 2);
            var boxRect = new Rectangle(boxX, boxY, boxSize, boxSize);
            DpiTheme.FillAndDrawRounded(
                g,
                boxRect,
                _theme.Px(3),
                selected ? _theme.AccentPrimary : Color.FromArgb(12, 17, 27),
                selected ? _theme.AccentPrimary : _theme.TextMuted,
                1f);

            if (selected)
            {
                TextRenderer.DrawText(
                    g, "✓", _theme.FontBadge,
                    new Rectangle(boxX - _theme.Px(2), boxY - _theme.Px(2), boxSize + _theme.Px(4), boxSize + _theme.Px(4)),
                    _theme.AccentOnPrimaryText,
                    TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix);
            }

            string tierSuffix = cell.Tier switch
            {
                CoreTier.Performance => " P",
                CoreTier.EfficiencyRing => " E",
                CoreTier.EfficiencyLowPower => " LP",
                _ => string.Empty
            };

            string label = string.Create(CultureInfo.InvariantCulture, $"CPU {cell.IndexInGroup}{tierSuffix}");
            Color textColor = !Enabled
                ? _theme.TextMuted
                : selected
                    ? _theme.TextPrimary
                    : cell.Tier switch
                    {
                        CoreTier.Performance => _theme.TierPCore,
                        CoreTier.EfficiencyRing => _theme.TierECore,
                        CoreTier.EfficiencyLowPower => _theme.TierLpECore,
                        _ => (cell.IsSmtSibling ? _theme.TextSecondary : _theme.TextPrimary)
                    };

            var labelRect = new Rectangle(boxRect.Right + _theme.Px(5), cell.Bounds.Y, Math.Max(10, cell.Bounds.Right - boxRect.Right - _theme.Px(6)), cell.Bounds.Height);
            TextRenderer.DrawText(
                g,
                label,
                selected ? _theme.FontMonoBold : _theme.FontMono,
                labelRect,
                textColor,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
        }
    }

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
        if (!Enabled) return;
        Focus();
        int hit = HitTest(e.Location);
        if (hit >= 0)
        {
            _focusedIndex = hit;
            ToggleIndex(hit);
        }
    }

    protected override bool IsInputKey(Keys keyData) =>
        keyData is Keys.Left or Keys.Right or Keys.Up or Keys.Down or Keys.Home or Keys.End or Keys.Space or Keys.Enter
        || base.IsInputKey(keyData);

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (!Enabled || _layout.Cells.Count == 0) return;

        int step = Math.Max(1, _layout.Columns);
        switch (e.KeyCode)
        {
            case Keys.Right:
                _focusedIndex = Math.Min(_layout.Cells.Count - 1, _focusedIndex + 1);
                Invalidate();
                e.Handled = true;
                break;
            case Keys.Left:
                _focusedIndex = Math.Max(0, _focusedIndex - 1);
                Invalidate();
                e.Handled = true;
                break;
            case Keys.Down:
                _focusedIndex = Math.Min(_layout.Cells.Count - 1, _focusedIndex + step);
                Invalidate();
                e.Handled = true;
                break;
            case Keys.Up:
                _focusedIndex = Math.Max(0, _focusedIndex - step);
                Invalidate();
                e.Handled = true;
                break;
            case Keys.Home:
                _focusedIndex = 0;
                Invalidate();
                e.Handled = true;
                break;
            case Keys.End:
                _focusedIndex = _layout.Cells.Count - 1;
                Invalidate();
                e.Handled = true;
                break;
            case Keys.Space:
            case Keys.Enter:
                ToggleIndex(_focusedIndex);
                e.Handled = true;
                break;
        }
    }

    private int HitTest(Point pt)
    {
        for (int i = 0; i < _layout.Cells.Count; i++)
        {
            if (_layout.Cells[i].Bounds.Contains(pt))
            {
                return i;
            }
        }
        return -1;
    }

    private void ToggleIndex(int cellIndex)
    {
        if (cellIndex < 0 || cellIndex >= _layout.Cells.Count) return;
        int cpu = _layout.Cells[cellIndex].IndexInGroup;
        if (cpu is < 0 or >= 64) return;
        AffinityMask = _mask ^ (1UL << cpu);
    }

    protected override AccessibleObject CreateAccessibilityInstance() => new CpuGridAccessibleObject(this);

    private sealed class CpuGridAccessibleObject : ControlAccessibleObject
    {
        private readonly CpuAffinityGridControl _owner;

        public CpuGridAccessibleObject(CpuAffinityGridControl owner) : base(owner)
        {
            _owner = owner;
        }

        public override int GetChildCount() => _owner._layout.Cells.Count;

        public override AccessibleObject? GetChild(int index)
        {
            if (index < 0 || index >= _owner._layout.Cells.Count) return null;
            return new CpuCellAccessibleObject(_owner, index);
        }
    }

    private sealed class CpuCellAccessibleObject : AccessibleObject
    {
        private readonly CpuAffinityGridControl _owner;
        private readonly int _index;

        public CpuCellAccessibleObject(CpuAffinityGridControl owner, int index)
        {
            _owner = owner;
            _index = index;
        }

        public override string Name =>
            _index < _owner._layout.Cells.Count
                ? $"CPU {_owner._layout.Cells[_index].IndexInGroup} ({_owner._layout.Cells[_index].Tier})"
                : "CPU";

        public override AccessibleRole Role => AccessibleRole.CheckButton;

        public override AccessibleStates State
        {
            get
            {
                var st = AccessibleStates.Focusable;
                if (_index < _owner._layout.Cells.Count)
                {
                    int cpu = _owner._layout.Cells[_index].IndexInGroup;
                    if (cpu is >= 0 and < 64 && (_owner._mask & (1UL << cpu)) != 0)
                    {
                        st |= AccessibleStates.Checked;
                    }
                }
                if (_owner.Focused && _owner._focusedIndex == _index)
                {
                    st |= AccessibleStates.Focused;
                }
                return st;
            }
        }

        public override Rectangle Bounds =>
            _index < _owner._layout.Cells.Count
                ? _owner.RectangleToScreen(_owner._layout.Cells[_index].Bounds)
                : Rectangle.Empty;

        public override void DoDefaultAction() => _owner.ToggleIndex(_index);
    }
}
