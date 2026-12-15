using System.ComponentModel;
using System.Globalization;
using Exovance.Core;

namespace Exovance.UI;

/// <summary>
/// Single-HWND custom-painted Physical-Core Pod CPU affinity selector.
/// Renders rounded physical-core pods (#0, #1, ...) with Midnight Violet checkboxes,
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

    private int _availableWidth;
    internal void FitWidth(int availableWidth)
    {
        if (_availableWidth == availableWidth) return;
        _availableWidth = availableWidth;
        RecalculateLayout();
        Invalidate();
    }

    public void RecalculateLayout()
    {
        var sampleSize = TextRenderer.MeasureText("CPU 63 LP", _theme.FontMonoBold, Size.Empty, TextFormatFlags.NoPadding);
        // Do not split SMT siblings across columns.
        _layout = CpuAffinityGridLayoutEngine.Compute(
            _cpus,
            _availableWidth > 0 ? _availableWidth : _theme.Px(370),
            _theme.Dpi,
            sampleSize.Width + _theme.Px(6),
            sampleSize.Height,
            maxColumns: 4);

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
            DpiTheme.FillAndDrawRounded(g, pod.Bounds, _theme.Px(7), _theme.BgControl, podBorder, 1f);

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
                : hovered ? _theme.BgControlHover : _theme.BgControl;

            Color slotBorder = selected
                ? _theme.AccentPrimary
                : hovered ? _theme.BorderHover : Color.Transparent;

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
                selected ? _theme.AccentFill : _theme.BgInset,
                selected ? _theme.BorderAccent : _theme.TextMuted,
                1f);

            if (selected)
            {
                using var check = new Pen(_theme.AccentOnPrimaryText, Math.Max(1.5f, _theme.Scale * 1.5f));
                g.DrawLines(check, [new Point(boxX + _theme.Px(2), boxY + _theme.Px(5)),
                    new(boxX + _theme.Px(5), boxY + _theme.Px(8)), new(boxX + _theme.Px(9), boxY + _theme.Px(3))]);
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
        if (!Enabled || e.Button != MouseButtons.Left) return;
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

        switch (e.KeyCode)
        {
            case Keys.Right:
            case Keys.Left:
            case Keys.Down:
            case Keys.Up:
                _focusedIndex = CpuAffinityGridLayoutEngine.Neighbor(_layout.Cells, _focusedIndex, e.KeyCode);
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
        if (!Enabled || cellIndex < 0 || cellIndex >= _layout.Cells.Count) return;
        int cpu = _layout.Cells[cellIndex].IndexInGroup;
        if (cpu is < 0 or >= 64) return;
        // Strip out-of-range bits (e.g., leftover after disabling SMT) when toggling a visible CPU.
        ulong validMask = 0UL;
        foreach (var c in _cpus)
        {
            if (c.IndexInGroup is >= 0 and < 64) validMask |= 1UL << c.IndexInGroup;
        }
        AffinityMask = (_mask & validMask) ^ (1UL << cpu);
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
                var st = _owner.Enabled ? AccessibleStates.Focusable : AccessibleStates.Unavailable;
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
