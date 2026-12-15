using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Drawing.Drawing2D;
using Exovance.Windows;

namespace Exovance.UI;

public enum ExovanceButtonVariant
{
    Secondary,
    PrimaryAccent,
    FilterChip,
    Warning
}

/// <summary>
/// Anti-aliased rounded dark studio button replacing classic square Win32 Button chrome.
/// </summary>
public sealed class ExovanceButton : Control
{
    private DpiTheme _theme;
    private bool _hovered;
    private bool _pressed;
    private bool _isActiveChip;
    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    internal Color? ChipAccent { get; init; }
    private ExovanceButtonVariant _variant;

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public ExovanceButtonVariant Variant
    {
        get => _variant;
        set { _variant = value; Invalidate(); }
    }

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public bool IsActiveChip
    {
        get => _isActiveChip;
        set { _isActiveChip = value; Invalidate(); }
    }

    public ExovanceButton(DpiTheme theme, string text, ExovanceButtonVariant variant = ExovanceButtonVariant.Secondary)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        _variant = variant;
        Text = text;
        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw |
            ControlStyles.Selectable,
            true);
        Cursor = Cursors.Hand;
        TabStop = true;
        AccessibleRole = AccessibleRole.PushButton;
    }

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        Invalidate();
    }

    protected override void OnTextChanged(EventArgs e)
    {
        base.OnTextChanged(e);
        AccessibleName = Text;
        Invalidate();
    }

    protected override void OnEnabledChanged(EventArgs e)
    {
        base.OnEnabledChanged(e);
        Cursor = Enabled ? Cursors.Hand : Cursors.Default;
        Invalidate();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        var parentBg = Parent?.BackColor ?? _theme.BgSurface;
        g.Clear(parentBg);

        var rect = new Rectangle(0, 0, Width - 1, Height - 1);
        int radius = _variant == ExovanceButtonVariant.FilterChip ? rect.Height / 2 : _theme.Px(7);

        Color fill;
        Color border;
        Color fg;

        if (!Enabled)
        {
            fill = _theme.BgControl;
            border = _theme.BorderInset;
            fg = _theme.TextMuted;
        }
        else if (_variant == ExovanceButtonVariant.FilterChip)
        {
            var accent = ChipAccent ?? _theme.BorderAccent;
            fill = _isActiveChip ? (ChipAccent.HasValue ? Color.FromArgb(35, accent) : _theme.AccentFill)
                : _hovered ? _theme.BgCardHover : _theme.BgCard;
            border = _isActiveChip || _hovered ? accent : _theme.BorderSubtle;
            fg = _isActiveChip && ChipAccent is null ? _theme.AccentOnPrimaryText : ChipAccent ?? _theme.TextPrimary;
        }
        else if (_variant == ExovanceButtonVariant.PrimaryAccent)
        {
            fill = _pressed
                ? _theme.AccentPrimaryDim
                : _hovered ? _theme.AccentFillHover : _theme.AccentFill;
            border = _theme.BorderAccent;
            fg = _theme.AccentOnPrimaryText;
        }
        else if (_variant == ExovanceButtonVariant.Warning)
        {
            fill = _hovered ? Color.FromArgb(251, 191, 36) : _theme.StatusWarn;
            border = fill;
            fg = Color.FromArgb(15, 15, 15);
        }
        else
        {
            fill = _pressed
                ? _theme.BgInset
                : _hovered ? _theme.BgCardHover : _theme.BgCard;
            border = _hovered || Focused ? _theme.BorderHover : _theme.BorderSubtle;
            fg = _theme.TextPrimary;
        }

        DpiTheme.FillAndDrawRounded(g, rect, radius, fill, border, Math.Max(1f, _theme.Scale));

        if (Focused && Enabled)
        {
            var focusRect = Rectangle.Inflate(rect, -_theme.Px(2), -_theme.Px(2));
            DpiTheme.FillAndDrawRounded(g, focusRect, Math.Max(2, radius - 2), Color.Transparent, _theme.AccentPrimary, Math.Max(1.5f, _theme.Scale));
        }

        var font = _variant == ExovanceButtonVariant.FilterChip ? _theme.FontSmall : _theme.FontBodyBold;
        TextRenderer.DrawText(
            g,
            Text,
            font,
            ClientRectangle,
            fg,
            TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
    }

    protected override void OnMouseEnter(EventArgs e) { base.OnMouseEnter(e); _hovered = true; Invalidate(); }
    protected override void OnMouseLeave(EventArgs e) { base.OnMouseLeave(e); _hovered = false; _pressed = false; Invalidate(); }
    protected override void OnMouseDown(MouseEventArgs e) { base.OnMouseDown(e); if (e.Button == MouseButtons.Left) { Focus(); _pressed = true; Invalidate(); } }
    protected override void OnMouseUp(MouseEventArgs e) { base.OnMouseUp(e); _pressed = false; Invalidate(); }
    protected override void OnGotFocus(EventArgs e) { base.OnGotFocus(e); Invalidate(); }
    protected override void OnLostFocus(EventArgs e) { base.OnLostFocus(e); Invalidate(); }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (Enabled && e.KeyCode is Keys.Space or Keys.Enter)
        {
            OnClick(EventArgs.Empty);
            e.Handled = true;
        }
    }
}

/// <summary>
/// Modern pill toggle switch replacing ugly default Win32 CheckBox.
/// </summary>
public sealed class ExovanceToggle : Control
{
    private DpiTheme _theme;
    private bool _checked;
    private bool _hovered;
    private string _onText = "Enabled";
    private string _offText = "Disabled";
    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    internal string UnavailableText { get; set; } = "Unavailable";

    public event EventHandler? CheckedChanged;

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public bool Checked
    {
        get => _checked;
        set
        {
            if (_checked != value)
            {
                _checked = value;
                Invalidate();
                CheckedChanged?.Invoke(this, EventArgs.Empty);
            }
        }
    }

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public string OnText
    {
        get => _onText;
        set { _onText = value ?? "Enabled"; Invalidate(); }
    }

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public string OffText
    {
        get => _offText;
        set { _offText = value ?? "Disabled"; Invalidate(); }
    }

    public ExovanceToggle(DpiTheme theme, bool initialChecked = false)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        _checked = initialChecked;
        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw |
            ControlStyles.Selectable,
            true);
        Cursor = Cursors.Hand;
        TabStop = true;
        AccessibleRole = AccessibleRole.CheckButton;
    }

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        Invalidate();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(Parent is DeviceCardControl ? _theme.BgInset : Parent?.BackColor ?? _theme.BgInset);

        int trackW = _theme.Px(38);
        int trackH = _theme.Px(20);
        int trackY = Math.Max(0, (Height - trackH) / 2);
        var trackRect = new Rectangle(1, trackY, trackW, trackH);

        Color trackFill = !Enabled
            ? _theme.BgControl
            : _checked
                ? (_hovered ? _theme.AccentFillHover : _theme.AccentFill)
                : (_hovered ? _theme.BgControlHover : Color.FromArgb(30, 34, 52));

        Color trackBorder = !Enabled
            ? _theme.BorderInset
            : Focused
                ? _theme.AccentPrimary
                : (_checked ? _theme.BorderAccent : _theme.BorderHover);

        DpiTheme.FillAndDrawRounded(g, trackRect, trackH / 2, trackFill, trackBorder, Math.Max(1f, _theme.Scale));

        int pad = _theme.Px(3);
        int knobSize = trackH - (pad * 2);
        int knobX = _checked ? (trackRect.Right - pad - knobSize) : (trackRect.Left + pad);
        var knobRect = new Rectangle(knobX, trackY + pad, knobSize, knobSize);

        var prev = g.SmoothingMode;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        try
        {
            using var knobBrush = new SolidBrush(!Enabled ? _theme.TextMuted : _checked ? _theme.AccentOnPrimaryText : _theme.TextPrimary);
            g.FillEllipse(knobBrush, knobRect);
        }
        finally
        {
            g.SmoothingMode = prev;
        }

        string status = !Enabled ? UnavailableText : (_checked ? _onText : _offText);
        var textRect = new Rectangle(trackRect.Right + _theme.Px(8), 0, Math.Max(10, Width - trackRect.Right - _theme.Px(8)), Height);
        Color fg = !Enabled ? _theme.TextMuted : (_checked ? _theme.AccentPrimary : _theme.TextSecondary);
        TextRenderer.DrawText(
            g, status, _theme.FontBodyBold, textRect, fg,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
    }

    protected override void OnMouseEnter(EventArgs e) { base.OnMouseEnter(e); _hovered = true; Invalidate(); }
    protected override void OnMouseLeave(EventArgs e) { base.OnMouseLeave(e); _hovered = false; Invalidate(); }
    protected override void OnMouseClick(MouseEventArgs e)
    {
        base.OnMouseClick(e);
        if (Enabled && e.Button == MouseButtons.Left)
        {
            Focus();
            Checked = !_checked;
        }
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (Enabled && e.KeyCode is Keys.Space or Keys.Enter)
        {
            Checked = !_checked;
            e.Handled = true;
        }
    }
}

/// <summary>
/// 100% custom-painted dark rounded dropdown replacing classic white/blue Win32 ComboBox.
/// Keeps the committed choice separate from the highlighted row in the open list.
/// </summary>
public sealed class ExovanceDropdown : Control
{
    private DpiTheme _theme;
    private readonly List<object> _items = new();
    private int _selectedIndex = -1;
    private bool _hovered;
    private ToolStripDropDown? _activePopup;
    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    internal Func<object, string> FormatItem { get; set; } = item => item.ToString() ?? string.Empty;

    public event EventHandler? SelectedIndexChanged;

    public IList<object> Items => _items;

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public int SelectedIndex
    {
        get => _selectedIndex;
        set
        {
            int clamped = _items.Count == 0 ? -1 : Math.Clamp(value, -1, _items.Count - 1);
            if (_selectedIndex != clamped)
            {
                _selectedIndex = clamped;
                Invalidate();
                SelectedIndexChanged?.Invoke(this, EventArgs.Empty);
            }
        }
    }

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public object? SelectedItem
    {
        get => _selectedIndex >= 0 && _selectedIndex < _items.Count ? _items[_selectedIndex] : null;
        set
        {
            if (value is null)
            {
                SelectedIndex = -1;
                return;
            }
            int idx = _items.FindIndex(x => Equals(x, value));
            if (idx >= 0)
            {
                SelectedIndex = idx;
            }
        }
    }

    public ExovanceDropdown(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw |
            ControlStyles.Selectable,
            true);
        Cursor = Cursors.Hand;
        TabStop = true;
        AccessibleRole = AccessibleRole.ComboBox;
    }

    public void SetItems(IEnumerable<object> items, int selectedIndex = 0)
    {
        _items.Clear();
        _items.AddRange(items);
        _selectedIndex = _items.Count > 0 ? Math.Clamp(selectedIndex, 0, _items.Count - 1) : -1;
        Invalidate();
    }

    public void UpdateTheme(DpiTheme theme)
    {
        if (!ReferenceEquals(theme, _theme))
        {
            _activePopup?.Dispose();
            _activePopup = null;
        }
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        Invalidate();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(Parent is DeviceCardControl ? _theme.BgInset : Parent?.BackColor ?? _theme.BgInset);

        var rect = new Rectangle(0, 0, Width - 1, Height - 1);
        Color fill = !Enabled
            ? _theme.BgInset
            : _hovered ? _theme.BgControlHover : _theme.BgControl;
        Color border = !Enabled
            ? _theme.BorderInset
            : Focused ? _theme.AccentPrimary : (_hovered ? _theme.BorderHover : _theme.BorderSubtle);

        DpiTheme.FillAndDrawRounded(g, rect, _theme.Px(7), fill, border, Math.Max(1f, _theme.Scale));

        string display = SelectedItem is { } item ? FormatItem(item) : "—";
        int arrowAreaW = _theme.Px(24);
        var textRect = new Rectangle(_theme.Px(10), 0, Math.Max(10, Width - arrowAreaW - _theme.Px(12)), Height);
        TextRenderer.DrawText(
            g,
            display,
            _theme.FontBody,
            textRect,
            Enabled ? _theme.TextPrimary : _theme.TextMuted,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);

        // Crisp vector chevron arrow
        var prev = g.SmoothingMode;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        try
        {
            int cx = Width - (arrowAreaW / 2) - _theme.Px(2);
            int cy = Height / 2;
            int s = _theme.Px(4);
            using var pen = new Pen(Enabled ? _theme.TextSecondary : _theme.TextMuted, Math.Max(1.5f, 1.5f * _theme.Scale))
            {
                StartCap = LineCap.Round,
                EndCap = LineCap.Round
            };
            g.DrawLines(pen, [new Point(cx - s, cy - (s / 2)), new Point(cx, cy + (s / 2) + 1), new Point(cx + s, cy - (s / 2))]);
        }
        finally
        {
            g.SmoothingMode = prev;
        }
    }

    protected override void OnMouseEnter(EventArgs e) { base.OnMouseEnter(e); _hovered = true; Invalidate(); }
    protected override void OnMouseLeave(EventArgs e) { base.OnMouseLeave(e); _hovered = false; Invalidate(); }
    protected override void OnGotFocus(EventArgs e) { base.OnGotFocus(e); Invalidate(); }
    protected override void OnLostFocus(EventArgs e) { base.OnLostFocus(e); Invalidate(); }

    protected override void OnMouseClick(MouseEventArgs e)
    {
        base.OnMouseClick(e);
        if (Enabled && e.Button == MouseButtons.Left)
        {
            Focus();
            ShowDarkPopup();
        }
    }

    protected override bool IsInputKey(Keys keyData) =>
        keyData is Keys.Up or Keys.Down or Keys.Space or Keys.Enter || base.IsInputKey(keyData);

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (!Enabled || _items.Count == 0) return;

        if (e.KeyCode == Keys.Down)
        {
            SelectedIndex = Math.Min(_items.Count - 1, _selectedIndex + 1);
            e.Handled = true;
        }
        else if (e.KeyCode == Keys.Up)
        {
            SelectedIndex = Math.Max(0, _selectedIndex - 1);
            e.Handled = true;
        }
        else if (e.KeyCode is Keys.Space or Keys.Enter)
        {
            ShowDarkPopup();
            e.Handled = true;
        }
    }

    private void ShowDarkPopup()
    {
        if (_items.Count == 0) return;
        _activePopup?.Dispose();

        var popup = new ToolStripDropDown
        {
            AutoSize = false,
            Margin = Padding.Empty,
            Padding = new Padding(2),
            BackColor = _theme.BgCard,
            ForeColor = _theme.TextPrimary,
            DropShadowEnabled = true
        };

        var listBox = new DarkPopupListBox(_theme, _items.Select(FormatItem).ToArray(), _selectedIndex)
        {
            BorderStyle = BorderStyle.None
        };

        int itemH = _theme.Px(28);
        int visibleRows = Math.Clamp(_items.Count, 1, 10);
        int popupW = Math.Max(Width, _items.Max(item => TextRenderer.MeasureText(FormatItem(item), _theme.FontBodyBold).Width) + _theme.Px(42) + (_items.Count > visibleRows ? SystemInformation.VerticalScrollBarWidth : 0));
        int popupH = (visibleRows * itemH) + _theme.Px(6);
        listBox.Size = new Size(popupW - 4, popupH - 4);

        var host = new ToolStripControlHost(listBox)
        {
            Margin = Padding.Empty,
            Padding = Padding.Empty,
            AutoSize = false,
            Size = listBox.Size
        };

        popup.Size = new Size(popupW, popupH);
        popup.Items.Add(host);

        listBox.ItemCommitted += (_, idx) =>
        {
            popup.Close();
            SelectedIndex = idx;
        };

        _activePopup = popup;
        popup.Show(this, new Point(0, Height + _theme.Px(2)));
        listBox.Focus();
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            _activePopup?.Dispose();
            _activePopup = null;
        }
        base.Dispose(disposing);
    }

    internal sealed class DarkPopupListBox : ListBox
    {
        private readonly DpiTheme _theme;
        internal int CommittedIndex { get; }
        public event EventHandler<int>? ItemCommitted;

        public DarkPopupListBox(DpiTheme theme, IReadOnlyList<object> items, int selectedIdx)
        {
            _theme = theme;
            CommittedIndex = selectedIdx;
            DrawMode = DrawMode.OwnerDrawFixed;
            ItemHeight = theme.Px(28);
            BackColor = theme.BgCard;
            ForeColor = theme.TextPrimary;
            Font = theme.FontBody;
            IntegralHeight = false;

            foreach (var item in items)
            {
                Items.Add(item);
            }

            if (selectedIdx >= 0 && selectedIdx < Items.Count)
            {
                SelectedIndex = selectedIdx;
            }
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            NativeDarkThemeApi.ApplyDarkScrollbars(Handle);
        }

        protected override void OnDrawItem(DrawItemEventArgs e)
        {
            if (e.Index < 0 || e.Index >= Items.Count) return;
            bool highlighted = (e.State & DrawItemState.Selected) != 0;
            bool current = e.Index == CommittedIndex;
            using var bg = new SolidBrush(highlighted ? _theme.BgSelectedStrong : _theme.BgCard);
            e.Graphics.FillRectangle(bg, e.Bounds);
            int P(int n) => _theme.Px(n);
            if (current)
            {
                int x = e.Bounds.Left + P(8);
                int y = e.Bounds.Top + e.Bounds.Height / 2;
                var prev = e.Graphics.SmoothingMode;
                e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
                using var pen = new Pen(_theme.AccentPrimary, 2 * _theme.Scale) { LineJoin = LineJoin.Round };
                e.Graphics.DrawLines(pen, [new Point(x, y), new Point(x + P(4), y + P(4)), new Point(x + P(11), y - P(4))]);
                e.Graphics.SmoothingMode = prev;
            }
            var textRect = new Rectangle(e.Bounds.X + P(26), e.Bounds.Y, Math.Max(1, e.Bounds.Width - P(30)), e.Bounds.Height);
            TextRenderer.DrawText(e.Graphics, Items[e.Index]?.ToString(), current ? _theme.FontBodyBold : _theme.FontBody,
                textRect, current ? _theme.AccentPrimary : _theme.TextPrimary,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
        }

        protected override void OnMouseMove(MouseEventArgs e)
        {
            base.OnMouseMove(e);
            int idx = IndexFromPoint(e.Location);
            if (idx >= 0 && idx != SelectedIndex)
            {
                SelectedIndex = idx;
            }
        }

        protected override void OnMouseClick(MouseEventArgs e)
        {
            base.OnMouseClick(e);
            int idx = IndexFromPoint(e.Location);
            if (e.Button == MouseButtons.Left && idx >= 0)
            {
                ItemCommitted?.Invoke(this, idx);
            }
        }

        protected override void OnKeyDown(KeyEventArgs e)
        {
            base.OnKeyDown(e);
            if (e.KeyCode is Keys.Enter or Keys.Space && SelectedIndex >= 0)
            {
                ItemCommitted?.Invoke(this, SelectedIndex);
                e.Handled = true;
            }
        }
    }
}

/// <summary>
/// Custom-painted dark segmented navigation bar replacing ugly white Win32 TabControl.
/// </summary>
public sealed class ExovanceTabStrip : Control
{
    private DpiTheme _theme;
    private readonly List<(string Title, Rectangle Bounds)> _tabs = new();
    private int _selectedIndex;
    private int _hoverIndex = -1;

    public event EventHandler<int>? SelectedIndexChanged;

    [DesignerSerializationVisibility(DesignerSerializationVisibility.Hidden)]
    public int SelectedIndex
    {
        get => _selectedIndex;
        set
        {
            if (_tabs.Count == 0) return;
            int clamped = Math.Clamp(value, 0, _tabs.Count - 1);
            if (_selectedIndex != clamped)
            {
                _selectedIndex = clamped;
                Invalidate();
                SelectedIndexChanged?.Invoke(this, _selectedIndex);
            }
        }
    }

    public ExovanceTabStrip(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw |
            ControlStyles.Selectable,
            true);
        Cursor = Cursors.Hand;
        TabStop = true;
    }

    public void SetTabs(IReadOnlyList<string> titles)
    {
        ArgumentNullException.ThrowIfNull(titles);
        _tabs.Clear();
        foreach (var t in titles)
        {
            _tabs.Add((t, Rectangle.Empty));
        }
        _selectedIndex = Math.Clamp(_selectedIndex, 0, Math.Max(0, _tabs.Count - 1));
        RecalculateTabBounds();
        Invalidate();
    }

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        RecalculateTabBounds();
        Invalidate();
    }

    protected override void OnResize(EventArgs e)
    {
        base.OnResize(e);
        RecalculateTabBounds();
    }

    private void RecalculateTabBounds()
    {
        if (_tabs.Count == 0) return;
        int x = _theme.MarginX(Width);
        int available = Math.Max(1, Width - 2 * x);
        int[] widths = _tabs.Select(t => TextRenderer.MeasureText(t.Title, _theme.FontBodyBold).Width + _theme.Px(52)).ToArray();
        int total = widths.Sum();
        for (int i = 0; i < _tabs.Count; i++)
        {
            int w = total > available ? (int)((long)widths[i] * available / total) : widths[i];
            _tabs[i] = (_tabs[i].Title, new Rectangle(x, 0, w, Height));
            x += w;
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgSurface);
        g.DrawLine(_theme.PenBorder, 0, Height - 1, Width, Height - 1);
        for (int i = 0; i < _tabs.Count; i++)
        {
            var (title, rect) = _tabs[i];
            bool active = i == _selectedIndex;
            bool hover = i == _hoverIndex;
            var fg = active ? _theme.AccentPrimary : hover ? _theme.TextPrimary : _theme.TextSecondary;
            if (hover && !active)
                g.FillRectangle(_theme.BrushBgCellHover, Rectangle.Inflate(rect, 0, -_theme.Px(2)));
            if (active)
            {
                var selected = Rectangle.Inflate(rect, -_theme.Px(2), -_theme.Px(5));
                DpiTheme.FillAndDrawRounded(g, selected, _theme.Px(8), _theme.BgSelected,
                    Focused ? _theme.AccentPrimary : _theme.BorderAccent, Math.Max(1f, _theme.Scale));
            }
            if (rect.Width >= TextRenderer.MeasureText(title, _theme.FontBodyBold).Width + _theme.Px(30))
            {
                Symbols.Draw(g, (Symbol)i, new Rectangle(rect.X + _theme.Px(11), rect.Y + (Height - _theme.Px(18)) / 2, _theme.Px(18), _theme.Px(18)), fg);
                rect.X += _theme.Px(24);
                rect.Width -= _theme.Px(24);
            }
            TextRenderer.DrawText(g, title, active ? _theme.FontBodyBold : _theme.FontBody, rect, fg,
                TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix | TextFormatFlags.EndEllipsis | TextFormatFlags.SingleLine);
        }
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        base.OnMouseMove(e);
        int hit = -1;
        for (int i = 0; i < _tabs.Count; i++)
        {
            if (_tabs[i].Bounds.Contains(e.Location)) { hit = i; break; }
        }
        if (hit != _hoverIndex)
        {
            _hoverIndex = hit;
            Invalidate();
        }
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
        if (_hoverIndex != -1) { _hoverIndex = -1; Invalidate(); }
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        Focus();
        for (int i = 0; i < _tabs.Count; i++)
        {
            if (_tabs[i].Bounds.Contains(e.Location))
            {
                SelectedIndex = i;
                break;
            }
        }
    }

    protected override bool IsInputKey(Keys keyData) =>
        keyData is Keys.Left or Keys.Right || base.IsInputKey(keyData);

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (e.KeyCode == Keys.Right) { SelectedIndex = Math.Min(_tabs.Count - 1, _selectedIndex + 1); e.Handled = true; }
        else if (e.KeyCode == Keys.Left) { SelectedIndex = Math.Max(0, _selectedIndex - 1); e.Handled = true; }
    }
}

/// <summary>
/// Scrollable container with native Windows 11 Dark Mode scrollbars (zero white scrollbar glare).
/// </summary>
public class ExovanceDarkScrollPanel : Panel
{
    public ExovanceDarkScrollPanel()
    {
        DoubleBuffered = true;
        AutoScroll = true;
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        NativeDarkThemeApi.ApplyDarkScrollbars(Handle);
    }
}

/// <summary>
/// 100% pure custom-painted dark table control (replaces Win32 ListView + SysHeader32 completely).
/// Eliminates the classic Win32 white trailing header rectangle, auto-stretches columns proportionally,
/// and uses native Windows 11 Dark Mode scrollbars.
/// </summary>
public sealed class ExovanceDarkListView : ExovanceDarkScrollPanel
{
    public sealed class ColumnDef
    {
        public string Text { get; set; }
        public int Width { get; set; }
        public ColumnDef(string text, int width) { Text = text; Width = width; }
    }

    public sealed class ColumnCollection : Collection<ColumnDef>
    {
        private readonly ExovanceDarkListView _owner;
        public ColumnCollection(ExovanceDarkListView owner) => _owner = owner;
        public void Add(string text, int width)
        {
            base.Add(new ColumnDef(text, width));
            _owner.RecalculateVirtualSize();
        }
    }

    public sealed class ItemCollection : Collection<ListViewItem>
    {
        private readonly ExovanceDarkListView _owner;
        public ItemCollection(ExovanceDarkListView owner) => _owner = owner;
        protected override void InsertItem(int index, ListViewItem item)
        {
            base.InsertItem(index, item);
            if (!_owner._updating) _owner.RecalculateVirtualSize();
        }
        protected override void ClearItems()
        {
            base.ClearItems();
            if (!_owner._updating) _owner.RecalculateVirtualSize();
        }
    }

    private DpiTheme _theme;
    private bool _updating;
    private int _selectedIndex = -1;
    private int _hoverIndex = -1;

    public ColumnCollection Columns { get; }
    public ItemCollection Items { get; }
    public int SelectedIndex => _selectedIndex;
    public event EventHandler<int>? SelectedIndexChanged;

    public ExovanceDarkListView(DpiTheme theme)
    {
        SetStyle(ControlStyles.StandardDoubleClick, true);
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        Columns = new ColumnCollection(this);
        Items = new ItemCollection(this);
        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw |
            ControlStyles.Selectable,
            true);
        BackColor = theme.BgInset;
        ForeColor = theme.TextPrimary;
    }

    public void BeginUpdate() => _updating = true;

    public void EndUpdate()
    {
        _updating = false;
        RecalculateVirtualSize();
        Invalidate();
    }

    public void UpdateTheme(DpiTheme theme)
    {
        _theme = theme ?? throw new ArgumentNullException(nameof(theme));
        BackColor = theme.BgInset;
        ForeColor = theme.TextPrimary;
        RecalculateVirtualSize();
        Invalidate();
    }

    protected override void OnResize(EventArgs eventargs)
    {
        base.OnResize(eventargs);
        RecalculateVirtualSize();
    }

    private int HeaderHeight => _theme.Px(36);
    private int RowHeight => _theme.Px(32);

    private void RecalculateVirtualSize()
    {
        if (_theme is null) return;
        int totalH = HeaderHeight + (Items.Count * RowHeight) + _theme.Px(4);
        AutoScrollMinSize = new Size(0, totalH);
        Invalidate();
    }

    private int[] ComputeScaledColumnWidths(int availableW)
    {
        if (Columns.Count == 0) return Array.Empty<int>();
        int baseSum = Math.Max(1, Columns.Sum(c => Math.Max(30, c.Width)));
        var widths = new int[Columns.Count];
        int used = 0;

        for (int i = 0; i < Columns.Count; i++)
        {
            if (i == Columns.Count - 1)
            {
                widths[i] = Math.Max(_theme.Px(60), availableW - used);
            }
            else
            {
                int w = (int)Math.Round((double)Math.Max(30, Columns[i].Width) / baseSum * availableW);
                widths[i] = Math.Max(_theme.Px(48), w);
                used += widths[i];
            }
        }
        return widths;
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgInset);

        var outer = new Rectangle(0, 0, ClientSize.Width - 1, ClientSize.Height - 1);
        int usableW = Math.Max(100, ClientSize.Width);
        var colWidths = ComputeScaledColumnWidths(usableW);

        int scrollY = -AutoScrollPosition.Y;
        int headerH = HeaderHeight;
        int rowH = RowHeight;

        // 1. Draw Data Rows first (clipped below sticky header)
        var rowsClip = new Rectangle(1, headerH, Math.Max(1, ClientSize.Width - 2), Math.Max(1, ClientSize.Height - headerH - 1));
        using var oldClip = g.Clip;
        g.SetClip(rowsClip);

        for (int i = 0; i < Items.Count; i++)
        {
            int ry = headerH + (i * rowH) - scrollY;
            if (ry + rowH < headerH || ry > ClientSize.Height) continue;

            var item = Items[i];
            bool sel = i == _selectedIndex;
            bool hov = i == _hoverIndex;
            Color rowBg = sel
                ? _theme.BgSelectedStrong
                : hov
                    ? _theme.BgControlHover
                    : (i % 2 == 0 ? _theme.BgInset : _theme.BgSurface);

            var rowRect = new Rectangle(1, ry, usableW - 2, rowH);
            using (var bg = new SolidBrush(rowBg))
            {
                g.FillRectangle(bg, rowRect);
            }

            bool hasCustomFg = item.ForeColor != Color.Empty &&
                               item.ForeColor != SystemColors.WindowText &&
                               item.ForeColor.ToArgb() != Color.Black.ToArgb() &&
                               item.ForeColor != ForeColor;
            Color fg = hasCustomFg
                ? item.ForeColor
                : (sel ? _theme.AccentPrimary : _theme.TextPrimary);

            int cx = 0;
            for (int c = 0; c < colWidths.Length && c < item.SubItems.Count; c++)
            {
                var cellRect = new Rectangle(cx + _theme.Px(10), ry, Math.Max(6, colWidths[c] - _theme.Px(14)), rowH);
                TextRenderer.DrawText(
                    g,
                    item.SubItems[c].Text,
                    _theme.FontMono,
                    cellRect,
                    fg,
                    TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
                cx += colWidths[c];
            }
        }

        g.Clip = oldClip;

        // 2. Draw Sticky Full-Width Dark Header Bar (100% dark across entire width — ZERO white corner!)
        var headerRect = new Rectangle(0, 0, ClientSize.Width, headerH);
        g.FillRectangle(_theme.BrushBgSurface, headerRect);
        g.DrawLine(_theme.PenBorder, 0, headerH - 1, ClientSize.Width, headerH - 1);

        int hx = 0;
        for (int c = 0; c < colWidths.Length; c++)
        {
            var hCell = new Rectangle(hx + _theme.Px(10), 0, Math.Max(6, colWidths[c] - _theme.Px(14)), headerH);
            TextRenderer.DrawText(
                g,
                Columns[c].Text,
                _theme.FontBadge,
                hCell,
                _theme.TextSecondary,
                TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);

            hx += colWidths[c];
            if (c < colWidths.Length - 1)
            {
                g.DrawLine(_theme.PenInset, hx, _theme.Px(6), hx, headerH - _theme.Px(6));
            }
        }

        // Subtle rounded/crisp outer border
        g.DrawRectangle(_theme.PenInset, outer);
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        base.OnMouseMove(e);
        int hit = HitTestRow(e.Y);
        if (hit != _hoverIndex)
        {
            _hoverIndex = hit;
            Invalidate();
        }
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
        if (_hoverIndex != -1) { _hoverIndex = -1; Invalidate(); }
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        Focus();
        int hit = HitTestRow(e.Y);
        if (hit >= 0)
        {
            _selectedIndex = hit;
            Invalidate();
            SelectedIndexChanged?.Invoke(this, _selectedIndex);
        }
    }

    protected override bool IsInputKey(Keys keyData) =>
        keyData is Keys.Up or Keys.Down or Keys.Home or Keys.End || base.IsInputKey(keyData);

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (Items.Count == 0) return;
        int next = _selectedIndex < 0 ? 0 : _selectedIndex;
        switch (e.KeyCode)
        {
            case Keys.Down: next = Math.Min(Items.Count - 1, next + 1); break;
            case Keys.Up: next = Math.Max(0, next - 1); break;
            case Keys.Home: next = 0; break;
            case Keys.End: next = Items.Count - 1; break;
            default: return;
        }
        if (next != _selectedIndex)
        {
            _selectedIndex = next;
            Invalidate();
            SelectedIndexChanged?.Invoke(this, _selectedIndex);
        }
        e.Handled = true;
    }

    protected override void OnMouseDoubleClick(MouseEventArgs e)
    {
        base.OnMouseDoubleClick(e);
        int row = HitTestRow(e.Y);
        if (row < 0 || e.Button != MouseButtons.Left) return;
        string details = string.Join(Environment.NewLine + Environment.NewLine,
            Items[row].SubItems.Cast<ListViewItem.ListViewSubItem>().Zip(Columns, (value, column) => $"{column.Text}   {value.Text}"));
        MessageBox.Show(this, details, "Exovance", MessageBoxButtons.OK, MessageBoxIcon.Information);
    }

    private int HitTestRow(int y)
    {
        if (y < HeaderHeight) return -1;
        int scrollY = -AutoScrollPosition.Y;
        int idx = (y - HeaderHeight + scrollY) / Math.Max(1, RowHeight);
        return idx >= 0 && idx < Items.Count ? idx : -1;
    }
}

/// <summary>
/// Flicker-free double-buffered panel for custom-painted headers, toolbars, charts, and footers.
/// </summary>
public sealed class DoubleBufferedPanel : Panel
{
    public DoubleBufferedPanel()
    {
        SetStyle(
            ControlStyles.AllPaintingInWmPaint |
            ControlStyles.UserPaint |
            ControlStyles.OptimizedDoubleBuffer |
            ControlStyles.ResizeRedraw,
            true);
        DoubleBuffered = true;
    }
}
