using Exovance.Core;
using Exovance.Diagnostics;
using Exovance.Diagnostics.Irq;
using Exovance.Recovery;
using Exovance.Windows;
using System.Globalization;
using System.Text;

namespace Exovance.UI;

internal sealed class DiagnosticsWindow : Form
{
    private DpiTheme _theme;
    private readonly TextBox _body;
    private readonly DoubleBufferedPanel _chart;
    private readonly DoubleBufferedPanel _toolbar;
    private readonly Panel _paper;
    private readonly ExovanceButton _summaryBtn;
    private readonly ExovanceButton _measure;
    private readonly ExovanceButton _cpuChartBtn;
    private readonly ExovanceButton _history;
    private readonly ExovanceButton _compare;
    private readonly ExovanceButton _save;
    private readonly bool _ru;
    private readonly string _report;
    private readonly string _log;
    private readonly CpuTopologySnapshot? _topology;
    private readonly Action<InterruptTraceResult>? _onTraceCaptured;
    private bool _closeAfterStop;
    private bool _showCpuDistributionChart;
    private CancellationTokenSource? _running;
    private InterruptTraceResult? _trace;
    private string L(string ru, string en) => _ru ? ru : en;

    internal DiagnosticsWindow(
        UiLanguage language,
        ExovanceColorPalette palette,
        bool elevated,
        string report,
        string audit,
        IReadOnlyList<ChangeRecord> changes,
        string status,
        CpuTopologySnapshot? topology = null,
        InterruptTraceResult? existingTrace = null,
        Action<InterruptTraceResult>? onTraceCaptured = null)
    {
        _ru = language == UiLanguage.Ru;
        _report = report;
        _topology = topology;
        _trace = existingTrace;
        _onTraceCaptured = onTraceCaptured;
        _theme = new DpiTheme(DeviceDpi, palette);

        AutoScaleMode = AutoScaleMode.None;
        Text = L("Exovance 0.0.4 · Диагностика", "Exovance 0.0.4 · Diagnostics");
        Icon = AppIcon.Instance;
        StartPosition = FormStartPosition.CenterParent;
        BackColor = _theme.BgRoot;

        _toolbar = new DoubleBufferedPanel { Dock = DockStyle.Top, BackColor = _theme.BgSurface };
        ExovanceButton MakeBtn(string text)
        {
            var b = new ExovanceButton(_theme, text);
            _toolbar.Controls.Add(b);
            return b;
        }

        _summaryBtn = MakeBtn(L("Состояние", "Overview"));
        _measure = MakeBtn("ISR / DPC · 10 s");
        _measure.Variant = ExovanceButtonVariant.PrimaryAccent;
        _cpuChartBtn = MakeBtn(L("DPC по CPU", "DPC by CPU"));
        _cpuChartBtn.Enabled = _trace is not null;
        _history = MakeBtn(L("История", "History"));
        _compare = MakeBtn(L("Сравнить TXT", "Compare TXT"));
        _save = MakeBtn(L("Сохранить", "Save view"));

        _body = new TextBox
        {
            Multiline = true, ReadOnly = true, ScrollBars = ScrollBars.Both, WordWrap = false, Dock = DockStyle.Fill,
            BorderStyle = BorderStyle.None, BackColor = _theme.BgRoot, ForeColor = _theme.TextPrimary, Font = _theme.FontMono
        };
        _body.HandleCreated += (_, _) => NativeDarkThemeApi.ApplyDarkScrollbars(_body.Handle);

        _paper = new Panel { Dock = DockStyle.Fill, BackColor = _theme.BgRoot };
        _paper.Controls.Add(_body);

        _chart = new DoubleBufferedPanel { Dock = DockStyle.Top, Visible = false, BackColor = _theme.BgCard };
        _chart.Paint += DrawChart;
        _chart.Resize += (_, _) => _chart.Invalidate();

        Controls.AddRange([_paper, _chart, _toolbar]);

        var sb = new StringBuilder(status).AppendLine().AppendLine();
        foreach (var item in changes)
        {
            sb.AppendLine(CultureInfo.InvariantCulture, $"{item.Utc.LocalDateTime:yyyy-MM-dd HH:mm:ss}    {item.Profile}");
            foreach (var entry in item.Changes) sb.Append("    ").AppendLine(entry);
            sb.AppendLine();
        }
        _log = sb.ToString();
        string overview = status + Environment.NewLine + audit + Environment.NewLine + _report;

        _summaryBtn.Click += (_, _) => { if (_running is null) ShowText(overview); };
        _cpuChartBtn.Click += (_, _) =>
        {
            if (_trace is null) return;
            _showCpuDistributionChart = !_showCpuDistributionChart;
            _cpuChartBtn.Text = _showCpuDistributionChart
                ? L("График по секундам", "Timeline Chart")
                : L("DPC по CPU", "DPC by CPU");
            ShowTraceView(_trace);
        };
        _history.Click += (_, _) => ShowText(_log);
        _compare.Click += (_, _) => Compare();
        _save.Click += (_, _) => SaveText();
        _measure.Click += async (_, _) =>
        {
            if (_running is not null)
            {
                _measure.Enabled = false;
                _measure.Text = L("Остановка...", "Stopping...");
                ApplyThemeAndLayout();
                _running.Cancel();
                return;
            }
            if (!elevated)
            {
                ShowText(L("Для записи ETW откройте EXE от имени администратора.", "Reopen the EXE as administrator for ETW."));
                return;
            }
            _summaryBtn.Enabled = false;
            try { await MeasureAsync(); }
            finally { if (!IsDisposed) _summaryBtn.Enabled = true; }
        };

        MinimumSize = new Size(_theme.Px(700), _theme.Px(440));
        ClientSize = new Size(_theme.Px(1040), _theme.Px(660));
        ApplyThemeAndLayout();
        ShowText(overview);
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        NativeDarkThemeApi.ApplyImmersiveDarkWindowChrome(Handle);
    }

    protected override void OnResize(EventArgs e)
    {
        base.OnResize(e);
        if (_theme is not null && _toolbar is not null)
        {
            ApplyThemeAndLayout();
        }
    }

    protected override void OnDpiChanged(DpiChangedEventArgs e)
    {
        base.OnDpiChanged(e);
        var old = _theme;
        _theme = new DpiTheme(e.DeviceDpiNew, old.Palette);
        MinimumSize = new Size(_theme.Px(700), _theme.Px(440));
        ApplyThemeAndLayout();
        old.Dispose();
    }

    private void ApplyThemeAndLayout()
    {
        int P(int n) => _theme.Px(n);
        BackColor = _theme.BgRoot;
        _paper.BackColor = _theme.BgRoot;
        _paper.Padding = new Padding(P(16));
        _toolbar.BackColor = _theme.BgSurface;
        _chart.BackColor = _theme.BgCard;
        _chart.Height = P(164);

        _body.BackColor = _theme.BgRoot;
        _body.ForeColor = _theme.TextPrimary;
        _body.ResetFont();
        _body.Font = _theme.FontMono;

        int pad = P(12);
        int gap = P(8);
        int x = pad;
        int y = pad;
        int btnH = P(32);
        int right = Math.Max(P(640), ClientSize.Width - pad);

        foreach (var btn in new[] { _summaryBtn, _measure, _cpuChartBtn, _history, _compare, _save })
        {
            btn.UpdateTheme(_theme);
            int w = Math.Max(P(100), TextRenderer.MeasureText(btn.Text, _theme.FontBodyBold).Width + P(22));
            if (x + w > right && x > pad)
            {
                x = pad;
                y += btnH + gap;
            }
            btn.SetBounds(x, y, w, btnH);
            x += w + gap;
        }

        _toolbar.Height = y + btnH + pad;
        _chart.Invalidate();
    }

    private void ShowText(string value, bool graph = false)
    {
        _chart.Visible = graph;
        _chart.Invalidate();
        _body.Text = value.ReplaceLineEndings();
        _body.Select(0, 0);
        _body.ScrollToCaret();
    }

    private void ShowTraceView(InterruptTraceResult trace)
    {
        var sb = new StringBuilder(trace.Report()).AppendLine();
        sb.AppendLine("Second    CPU %      ISR max (µs)     DPC max (µs)");
        int i = 0;
        foreach (var b in trace.Seconds)
        {
            string cpuStr = b.CpuPercent.HasValue ? b.CpuPercent.Value.ToString("F1", CultureInfo.InvariantCulture) : "N/A";
            sb.AppendLine(CultureInfo.InvariantCulture, $"{++i,6}    {cpuStr,5}      {b.MaxIsrUs,12:F2}     {b.MaxDpcUs,12:F2}");
        }
        ShowText(sb.ToString(), graph: true);
    }

    private async Task MeasureAsync()
    {
        using var cts = new CancellationTokenSource();
        _running = cts;
        _history.Enabled = _compare.Enabled = _save.Enabled = _cpuChartBtn.Enabled = false;
        _measure.Text = L("Остановить", "Cancel");
        ApplyThemeAndLayout();
        ShowText(L("ETW · 10 секунд. Воспроизведите нагрузку. Измеряем время выполнения обработчиков ISR/DPC (не полный Input Lag).",
            "ETW · 10 seconds. Reproduce the workload. Measuring kernel ISR/DPC handler durations (not total Input Lag)."));
        try
        {
            _trace = await Task.Run(() => InterruptTrace.Capture(cts.Token, _topology), cts.Token);
            if (IsDisposed) return;
            _onTraceCaptured?.Invoke(_trace);
            _showCpuDistributionChart = true;
            _cpuChartBtn.Text = L("График по секундам", "Timeline Chart");
            ShowTraceView(_trace);
        }
        catch (OperationCanceledException) { if (!IsDisposed) ShowText(L("Замер отменён.", "Capture cancelled.")); }
        catch (Exception ex) { if (!IsDisposed) ShowText(L("ETW недоступен. ", "ETW unavailable. ") + ex.Message); }
        finally
        {
            _running = null;
            if (!IsDisposed)
            {
                _measure.Enabled = true;
                _history.Enabled = _compare.Enabled = _save.Enabled = true;
                _cpuChartBtn.Enabled = _trace is not null;
                _measure.Text = "ISR / DPC · 10 s";
                ApplyThemeAndLayout();
                if (_closeAfterStop) Close();
            }
        }
    }

    private void DrawChart(object? sender, PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgCard);
        if (_trace is null || _chart.Width < _theme.Px(120) || _chart.Height < _theme.Px(60)) return;

        if (_showCpuDistributionChart && _trace.PerCpu is { Count: > 0 } perCpu)
        {
            DrawCpuDistributionChart(g, perCpu);
            return;
        }

        var rows = _trace.Seconds;
        if (rows.Count == 0) return;

        double max = Math.Max(1.0, rows.Max(r => Math.Max(r.MaxIsrUs, r.MaxDpcUs)));
        g.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
        int pad = Math.Max(_theme.Px(12), _chart.Height / 8);
        int width = Math.Max(_theme.Px(40), (_chart.Width - pad * 4) / 3);
        int plotH = Math.Max(10, _chart.Height - (3 * pad));

        void Series(int n, Color color, string label, Func<TraceBucket, double?> select, double scale)
        {
            int left = pad + n * (width + pad);
            TextRenderer.DrawText(g, label, _theme.FontBodyBold, new Rectangle(left, pad / 2, width, _theme.Px(20)), color,
                TextFormatFlags.Left | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
            using var brush = new SolidBrush(color);
            int step = Math.Max(2, width / rows.Count);
            int bottom = _chart.Height - pad;
            g.DrawLine(_theme.PenBorder, left, bottom, left + width, bottom);
            for (int i = 0; i < rows.Count; i++)
            {
                if (select(rows[i]) is not double v) continue;
                int h = Math.Clamp((int)Math.Round(plotH * v / scale), 0, plotH);
                g.FillRectangle(brush, left + step * i, bottom - h, Math.Max(1, step - 4), h);
            }
        }

        Series(0, _theme.AccentPrimary, $"ISR · max {rows.Max(b => b.MaxIsrUs):F1} µs", b => b.MaxIsrUs, max);
        Series(1, _theme.AccentSecondary, $"DPC · max {rows.Max(b => b.MaxDpcUs):F1} µs", b => b.MaxDpcUs, max);
        Series(2, _theme.StatusWarn, "CPU · 0–100%", b => b.CpuPercent, 100);
    }

    private void DrawCpuDistributionChart(Graphics g, IReadOnlyDictionary<int, CpuInterruptSummary> perCpu)
    {
        var ordered = perCpu.Values.OrderBy(c => c.LogicalCpu).ToArray();
        if (ordered.Length == 0) return;

        int pad = _theme.Px(14);
        int headerH = _theme.Px(24);
        int footerH = _theme.Px(20);
        int plotW = Math.Max(40, _chart.Width - (pad * 2));
        int plotH = Math.Max(16, _chart.Height - headerH - footerH - pad);
        int bottom = _chart.Height - footerH;

        double peak = ordered.Max(c => Math.Max(c.Dpc.P99Us ?? 0, c.Isr.P99Us ?? 0));
        double maxP99 = Math.Max(1.0, peak);
        string prefix = ordered.Any(c => c.Dpc.IsApproximate || c.Isr.IsApproximate) ? "~" : "";
        string title = L(
            $"Распределение DPC P99 (янтарь) / ISR P99 (фиолет) по CPU · Пик P99: {prefix}{peak:F2} µs · Событий: {_trace!.ProcessedEvents:N0}",
            $"Per-CPU DPC P99 (Amber) / ISR P99 (Violet) Distribution · Peak P99: {prefix}{peak:F2} µs · Events: {_trace!.ProcessedEvents:N0}");
        TextRenderer.DrawText(g, title, _theme.FontBodyBold, new Rectangle(pad, _theme.Px(4), plotW, headerH), _theme.TextPrimary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);

        g.DrawLine(_theme.PenBorder, pad, bottom, pad + plotW, bottom);

        int slotW = Math.Max(4, plotW / ordered.Length);
        int barW = Math.Max(2, (slotW - _theme.Px(4)) / 2);
        using var dpcBrush = new SolidBrush(_theme.AccentSecondary);
        using var isrBrush = new SolidBrush(_theme.AccentPrimary);

        for (int i = 0; i < ordered.Length; i++)
        {
            var c = ordered[i];
            int x = pad + (i * slotW);
            int dpcH = Math.Clamp((int)Math.Round(plotH * (c.Dpc.P99Us ?? 0) / maxP99), 0, plotH);
            int isrH = Math.Clamp((int)Math.Round(plotH * (c.Isr.P99Us ?? 0) / maxP99), 0, plotH);

            if (dpcH > 0) g.FillRectangle(dpcBrush, x + 1, bottom - dpcH, barW, dpcH);
            if (isrH > 0) g.FillRectangle(isrBrush, x + 1 + barW, bottom - isrH, barW, isrH);

            if (slotW >= _theme.Px(22) || i % 2 == 0)
            {
                TextRenderer.DrawText(g, c.LogicalCpu.ToString(CultureInfo.InvariantCulture), _theme.FontSmall,
                    new Rectangle(x, bottom + _theme.Px(2), slotW, footerH - _theme.Px(2)), _theme.TextMuted,
                    TextFormatFlags.HorizontalCenter | TextFormatFlags.Top | TextFormatFlags.NoPrefix);
            }
        }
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
