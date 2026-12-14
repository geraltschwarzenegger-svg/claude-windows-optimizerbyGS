using System.Runtime.InteropServices;

namespace Exovance.DpiLab;

internal static class Program
{
    [STAThread]
    static void Main()
    {
        // Generated from ApplicationHighDpiMode in the project. Set it exactly once.
        ApplicationConfiguration.Initialize();
        Application.Run(new DemoWindow());
    }
}

internal sealed class DemoWindow : Form
{
    private readonly Panel viewport = new() { AutoScroll = true, Dock = DockStyle.Fill };
    private readonly Label heading = new()
    {
        Dock = DockStyle.Top, TextAlign = ContentAlignment.MiddleLeft,
        AutoEllipsis = true, ForeColor = Color.FromArgb(95, 231, 203)
    };
    private readonly SampleGrid grid = new();
    private bool pending;

    [DllImport("user32.dll")] private static extern nint GetWindowDpiAwarenessContext(nint hwnd);
    [DllImport("user32.dll")] private static extern bool AreDpiAwarenessContextsEqual(nint first, nint second);

    internal DemoWindow()
    {
        AutoScaleDimensions = new SizeF(96, 96);
        AutoScaleMode = AutoScaleMode.Dpi;
        BackColor = Color.FromArgb(13, 17, 22);
        StartPosition = FormStartPosition.CenterScreen;
        ClientSize = new Size(860, 480);
        viewport.Controls.Add(grid);
        Controls.Add(viewport);
        Controls.Add(heading);
        Shown += (_, _) => QueueLayout();
        DpiChanged += (_, _) => QueueLayout();
        viewport.ClientSizeChanged += (_, _) => QueueLayout();
        grid.DpiChangedAfterParent += (_, _) => QueueLayout();
        grid.FontChanged += (_, _) => QueueLayout();
    }

    private void QueueLayout()
    {
        if (pending || !IsHandleCreated || Disposing || IsDisposed) return;
        pending = true;
        BeginInvoke(() =>
        {
            pending = false;
            if (IsDisposed || Disposing || WindowState == FormWindowState.Minimized) return;
            int dpi = grid.DeviceDpi;
            bool pmv2 = AreDpiAwarenessContextsEqual(GetWindowDpiAwarenessContext(Handle), (nint)(-4));
            Text = $"Exovance · DPI Lab   |   {dpi} DPI   |   PMv2 = {pmv2}";
            int pad = GridMetrics.Px(16, dpi);
            heading.Text = "Учебный стенд   /   32 CPU   ·   Выбор только в памяти";
            heading.Padding = new Padding(pad, 0, pad, 0);
            heading.Height = Math.Max(GridMetrics.Px(60, dpi), heading.Font.Height + pad);
            // Use the child's own device pixels. Windows supplies the window bounds.
            grid.Reflow(viewport.ClientSize.Width - 2 * pad);
            var scroll = viewport.AutoScrollPosition;
            grid.Location = new Point(pad + scroll.X, scroll.Y);
            viewport.AutoScrollMinSize = new Size(grid.Width + 2 * pad, grid.Height + pad);
        });
    }
}

internal sealed class SampleGrid : Control
{
    private const int Count = 32;
    private readonly HashSet<int> selected = [2, 12, 14];
    private GridMetrics metrics;
    private int cursor;
    private const TextFormatFlags Flags = TextFormatFlags.NoPadding | TextFormatFlags.SingleLine |
        TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter | TextFormatFlags.NoPrefix;

    internal SampleGrid()
    {
        DoubleBuffered = true;
        TabStop = true;
        AccessibleName = "Демонстрационная сетка CPU";
        BackColor = Color.FromArgb(13, 17, 22);
        SetStyle(ControlStyles.Selectable | ControlStyles.ResizeRedraw, true);
    }

    internal void Reflow(int width)
    {
        using var graphics = CreateGraphics();
        var label = TextRenderer.MeasureText(graphics, "CPU 127", Font, Size.Empty, Flags);
        metrics = GridMetrics.Create(Count, width, DeviceDpi, label);
        Size = new Size(metrics.Width, metrics.Height);
        Invalidate();
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        base.OnPaint(e);
        using var normal = new SolidBrush(Color.FromArgb(29, 37, 46));
        using var active = new SolidBrush(Color.FromArgb(94, 231, 199));
        for (int i = 0; i < metrics.Count; i++)
        {
            var r = metrics.Cell(i);
            bool on = selected.Contains(i);
            e.Graphics.FillRectangle(on ? active : normal, r);
            TextRenderer.DrawText(e.Graphics, $"CPU {i}", Font, r, on ? BackColor : Color.White, Flags);
            int inset = GridMetrics.Px(4, DeviceDpi);
            if (Focused && cursor == i)
                ControlPaint.DrawFocusRectangle(e.Graphics, Rectangle.Inflate(r, -inset, -inset));
        }
    }

    private void Toggle(int index)
    {
        cursor = index;
        if (!selected.Add(index)) selected.Remove(index);
        Invalidate();
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        if (metrics.Count == 0 || e.Button != MouseButtons.Left) return;
        int index = metrics.Hit(e.Location);
        if (index >= 0) { Focus(); Toggle(index); }
    }

    protected override bool IsInputKey(Keys keyData) =>
        (keyData & Keys.KeyCode) is Keys.Up or Keys.Down or Keys.Left or Keys.Right || base.IsInputKey(keyData);

    protected override void OnKeyDown(KeyEventArgs e)
    {
        base.OnKeyDown(e);
        if (metrics.Count == 0) return;
        switch (e.KeyCode)
        {
            case Keys.Left: cursor--; break;
            case Keys.Right: cursor++; break;
            case Keys.Up: cursor -= metrics.Columns; break;
            case Keys.Down: cursor += metrics.Columns; break;
            case Keys.Space: Toggle(cursor); break;
            default: return;
        }
        cursor = Math.Clamp(cursor, 0, Count - 1);
        e.SuppressKeyPress = true;
        if (Parent is ScrollableControl host)
        {
            var r = metrics.Cell(cursor);
            var pos = host.AutoScrollPosition;
            int y = Math.Clamp(-pos.Y, Math.Max(0, r.Bottom - Math.Max(r.Height, host.ClientSize.Height)), r.Top);
            host.AutoScrollPosition = new Point(-pos.X, y);
        }
        Invalidate();
    }

    protected override void OnGotFocus(EventArgs e) { base.OnGotFocus(e); Invalidate(); }
    protected override void OnLostFocus(EventArgs e) { base.OnLostFocus(e); Invalidate(); }
}
