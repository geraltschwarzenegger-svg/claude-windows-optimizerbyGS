using Exovance.Diagnostics;
using Exovance.Diagnostics.Irq;
using Exovance.Recovery;
using Exovance.Windows;
using System.Globalization;
using System.Text;

namespace Exovance.UI;

internal sealed class DiagnosticsWindow : Form
{
    private readonly DpiTheme _theme;
    private readonly TextBox _body;
    private readonly Panel _chart;
    private readonly ExovanceButton _measure;
    private readonly ExovanceButton _history;
    private readonly ExovanceButton _compare;
    private readonly ExovanceButton _save;
    private readonly bool _ru;
    private readonly string _report;
    private readonly string _log;
    private bool _closeAfterStop;
    private CancellationTokenSource? _running;
    private InterruptTraceResult? _trace;
    private string L(string ru, string en) => _ru ? ru : en;

    internal DiagnosticsWindow(UiLanguage language, ExovanceColorPalette palette, bool elevated, string report,
        string audit, IReadOnlyList<ChangeRecord> changes, string status)
    {
        _ru = language == UiLanguage.Ru;
        _report = report;
        _theme = new DpiTheme(DeviceDpi, palette);
        AutoScaleDimensions = new SizeF(96, 96);
        AutoScaleMode = AutoScaleMode.Dpi;
        Text = L("Exovance · Диагностика", "Exovance · Diagnostics");
        Icon = AppIcon.Instance;
        StartPosition = FormStartPosition.CenterParent;
        BackColor = _theme.BgRoot;
        MinimumSize = new Size(640, 400);
        ClientSize = new Size(960, 600);
        var toolbar = new FlowLayoutPanel { Dock = DockStyle.Top, AutoSize = true, Padding = new Padding(12), BackColor = _theme.BgSurface };
        ExovanceButton Button(string text)
        {
            var b = new ExovanceButton(_theme, text) { Size = new Size(138, 34) };
            toolbar.Controls.Add(b);
            return b;
        }
        var summary = Button(L("Состояние", "Overview"));
        _measure = Button("ISR / DPC · 10 s");
        _measure.Variant = ExovanceButtonVariant.PrimaryAccent;
        _history = Button(L("История", "History"));
        _compare = Button(L("Сравнить TXT", "Compare TXT"));
        _save = Button(L("Сохранить", "Save view"));
        _body = new TextBox
        {
            Multiline = true, ReadOnly = true, ScrollBars = ScrollBars.Both, WordWrap = false, Dock = DockStyle.Fill,
            BorderStyle = BorderStyle.None, BackColor = _theme.BgRoot, ForeColor = _theme.TextPrimary, Font = _theme.FontMono
        };
        var paper = new Panel { Dock = DockStyle.Fill, Padding = new Padding(18) };
        paper.Controls.Add(_body);
        _chart = new Panel { Dock = DockStyle.Top, Height = 142, Visible = false, BackColor = _theme.BgCard };
        _chart.Paint += DrawChart;
        _chart.Resize += (_, _) => _chart.Invalidate();
        Controls.AddRange([paper, _chart, toolbar]);
        var sb = new StringBuilder(status).AppendLine().AppendLine();
        foreach (var item in changes)
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"{item.Utc.LocalDateTime:yyyy-MM-dd HH:mm:ss}    {item.Profile}");
            foreach (var entry in item.Changes) sb.Append("    ").AppendLine(entry);
            sb.AppendLine();
        }
        _log = sb.ToString();
        string overview = status + Environment.NewLine + audit + Environment.NewLine + _report;
        summary.Click += (_, _) => { if (_running is null) ShowText(overview); };
        _history.Click += (_, _) => ShowText(_log);
        _compare.Click += (_, _) => Compare();
        _save.Click += (_, _) => SaveText();
        _measure.Click += async (_, _) =>
        {
            if (_running is not null) { _running.Cancel(); return; }
            if (!elevated)
            {
                ShowText(L("Для записи ETW откройте EXE от имени администратора.", "Reopen the EXE as administrator for ETW."));
                return;
            }
            summary.Enabled = false;
            try { await MeasureAsync(); }
            finally { if (!IsDisposed) summary.Enabled = true; }
        };
        ShowText(overview);
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        NativeDarkThemeApi.ApplyImmersiveDarkWindowChrome(Handle);
    }

    private void ShowText(string value, bool graph = false)
    {
        _chart.Visible = graph;
        _chart.Invalidate();
        _body.Text = value.ReplaceLineEndings();
        _body.Select(0, 0);
        _body.ScrollToCaret();
    }

    private async Task MeasureAsync()
    {
        using var cts = new CancellationTokenSource();
        _running = cts;
        _history.Enabled = _compare.Enabled = _save.Enabled = false;
        _measure.Text = L("Остановить", "Cancel");
        ShowText(L("ETW · 10 секунд. Воспроизведите нагрузку. Измеряем время выполнения обработчиков.",
            "ETW · 10 seconds. Reproduce the workload. Measuring interrupt handler durations."));
        try
        {
            _trace = await Task.Run(() => InterruptTrace.Capture(cts.Token), cts.Token);
            if (IsDisposed) return;
            var sb = new StringBuilder(_trace.Report()).AppendLine();
            sb.AppendLine("Second    CPU %      ISR max (µs)     DPC max (µs)");
            int i = 0;
            foreach (var b in _trace.Seconds)
                sb.AppendLine(CultureInfo.InvariantCulture, $"{++i,6}    {b.CpuPercent,5:F1}      {b.MaxIsrUs,12:F2}     {b.MaxDpcUs,12:F2}");
            ShowText(sb.ToString(), true);
        }
        catch (OperationCanceledException) { if (!IsDisposed) ShowText(L("Замер отменён.", "Capture cancelled.")); }
        catch (Exception ex) { if (!IsDisposed) ShowText(L("ETW недоступен. ", "ETW unavailable. ") + ex.Message); }
        finally
        {
            _running = null;
            if (!IsDisposed)
            {
                _history.Enabled = _compare.Enabled = _save.Enabled = true;
                _measure.Text = "ISR / DPC · 10 s";
                if (_closeAfterStop) Close();
            }
        }
    }

    private void DrawChart(object? sender, PaintEventArgs e)
    {
        if (_trace is null) return;
        var rows = _trace.Seconds;
        double max = Math.Max(1, rows.Max(r => Math.Max(r.MaxIsrUs, r.MaxDpcUs)));
        var g = e.Graphics;
        g.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
        int pad = Math.Max(12, _chart.Height / 8);
        int width = (_chart.Width - pad * 4) / 3;
        void Series(int n, Color color, string label, Func<TraceBucket, double?> select, double scale)
        {
            int left = pad + n * (width + pad);
            TextRenderer.DrawText(g, label, _theme.FontBodyBold, new Point(left, pad / 2), color);
            using var brush = new SolidBrush(color);
            int step = Math.Max(2, width / rows.Count);
            int bottom = _chart.Height - pad;
            g.DrawLine(_theme.PenBorder, left, bottom, left + width, bottom);
            for (int i = 0; i < rows.Count; i++)
            {
                if (select(rows[i]) is not double v) continue;
                int h = (int)Math.Round((_chart.Height - 3 * pad) * v / scale);
                g.FillRectangle(brush, left + step * i, bottom - h, Math.Max(1, step - 4), h);
            }
        }
        Series(0, _theme.AccentPrimary, $"ISR · {rows.Max(b => b.MaxIsrUs):F1} µs", b => b.MaxIsrUs, max);
        Series(1, _theme.AccentSecondary, $"DPC · {rows.Max(b => b.MaxDpcUs):F1} µs", b => b.MaxDpcUs, max);
        Series(2, _theme.StatusWarn, "CPU · 0–100%", b => b.CpuPercent, 100);
    }

    private void Compare()
    {
        using var dialog = new OpenFileDialog { Filter = "Exovance report (*.txt)|*.txt" };
        if (dialog.ShowDialog(this) != DialogResult.OK) return;
        try
        {
            if (new FileInfo(dialog.FileName).Length > 4_194_304) throw new InvalidDataException("Maximum 4 MiB.");
            ShowText(L("− Сохранённый отчёт    + Текущий снимок\r\n\r\n", "− Saved report    + Current snapshot\r\n\r\n") +
                ReportComparison.Compare(File.ReadAllText(dialog.FileName), _report));
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or InvalidDataException) { ShowText(ex.Message); }
    }

    private void SaveText()
    {
        using var dialog = new SaveFileDialog { Filter = "Text (*.txt)|*.txt", FileName = $"exovance-view-{DateTime.UtcNow:yyyyMMdd-HHmmss}.txt" };
        if (dialog.ShowDialog(this) != DialogResult.OK) return;
        try { File.WriteAllText(dialog.FileName, _body.Text, Encoding.UTF8); }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { MessageBox.Show(this, ex.Message); }
    }

    protected override void OnFormClosing(FormClosingEventArgs e)
    {
        if (_running is not null) { _closeAfterStop = true; _running.Cancel(); e.Cancel = true; }
        base.OnFormClosing(e);
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) _running?.Cancel();
        base.Dispose(disposing);
        if (disposing) _theme.Dispose();
    }
}
