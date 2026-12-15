using Exovance.Core;
using Exovance.Diagnostics;
using Exovance.Diagnostics.Irq;
using Exovance.Optimization;
using Exovance.Recovery;
using System.Diagnostics;
using System.Globalization;
using System.Text;

namespace Exovance.UI;

public sealed partial class MainForm
{
    private ChangeRecord[] _history = ChangeHistory.Load();
    private readonly string _boot = ChangeHistory.BootId();
    private readonly ToolTip _hints = new();
    private ExovanceButton _diagnostics = null!;
    private InterruptTraceResult? _lastTrace;

    private static Dictionary<int, CoreMapCpuTelemetry>? BuildCoreMapTelemetry(InterruptTraceResult? trace)
    {
        if (trace?.PerCpu is not { Count: > 0 } perCpu) return null;
        var map = new Dictionary<int, CoreMapCpuTelemetry>(perCpu.Count);
        foreach (var (cpu, summary) in perCpu)
        {
            map[cpu] = new CoreMapCpuTelemetry(
                cpu,
                ToMetric(summary.Isr),
                ToMetric(summary.Dpc));
        }
        return map;

        static CoreMapTelemetryMetric ToMetric(LatencyMetricSummary m) =>
            new(m.Count, m.TotalUs, m.MeanUs, m.MedianUs, m.P95Us, m.P99Us, m.P999Us, m.MaxUs, m.IsApproximate, m.IsInsufficientForP999);
    }

    private OptimizationProfile SelectedProfile => _profileSelector.SelectedIndex switch
    {
        1 => OptimizationProfile.Compact,
        2 => OptimizationProfile.Competitive,
        _ => OptimizationProfile.Standard
    };

    private bool PendingRestart => ChangeHistory.NeedsRestart(_history.FirstOrDefault(), _boot,
        DateTimeOffset.UtcNow, TimeSpan.FromMilliseconds(Environment.TickCount64));

    private string _lastStatus = "";

    private CoreMapSnapshot CurrentLayout(HardwareSystemSnapshot snap, CoreMapViewMode mode = CoreMapViewMode.CurrentIrqLayout, string label = "Live Current IRQ Layout")
    {
        OptimizationPlanResult? compact = null;
        if (_history.FirstOrDefault() is { Profile: "Compact" } last &&
            last.Compare(snap.CurrentRegistryStates) is { Changed: 0, Missing: 0 })
        {
            var candidate = _planner.BuildPlan("verify", OptimizationProfile.Compact, snap.Cpu, snap.Devices, snap.CurrentRegistryStates, snap.ReservedCpuSets);
            if (!candidate.ExecutionPlan.HasWork && candidate.ExecutionPlan.BlockedCount == 0) compact = candidate;
        }
        return CoreMapAnalyzer.BuildFromLiveDevices(
            snap.Cpu,
            snap.Devices,
            compact,
            snap.ReservedCpuSets,
            BuildCoreMapTelemetry(_lastTrace), mode, label);
    }

    private string LastStatus()
    {
        if (_snapshot is null || _history.FirstOrDefault() is not { } last)
            return L("Сохранённых применений пока нет.", "No recorded changes yet.");
        var check = last.Compare(_snapshot.CurrentRegistryStates);
        return (PendingRestart ? L("↻ Нужна перезагрузка   ·   ", "↻ Restart pending   ·   ") : "") +
            L($"Последнее применение: {last.Profile}   ·   Совпало {check.Match}   ·   Изменено {check.Changed}   ·   Нет данных {check.Missing}",
              $"Last applied: {last.Profile}   ·   Matched {check.Match}   ·   Changed {check.Changed}   ·   Unknown {check.Missing}");
    }

    private void ShowDiagnostics()
    {
        if (_snapshot is null) return;
        var snap = _snapshot;
        var plan = _planner.BuildPlan("inspect", SelectedProfile, snap.Cpu, snap.Devices, snap.CurrentRegistryStates, snap.ReservedCpuSets);
        var sb = new StringBuilder().AppendLine().AppendLine(CultureInfo.InvariantCulture, $"IRQ  /  {SelectedProfile}");
        if (!string.IsNullOrEmpty(plan.ProfileComparisonNote)) sb.AppendLine(plan.ProfileComparisonNote);
        foreach (var d in plan.Decisions.Where(d => !d.Skipped))
            sb.AppendLine(CultureInfo.InvariantCulture, $"{d.FriendlyName}   ·   {d.Priority}\r\n  {d.Reason}");
        if (_liveCoreMap is not null)
        {
            foreach (var issue in _liveCoreMap.Issues) sb.AppendLine(CultureInfo.InvariantCulture, $"  ! {issue.Title} — {issue.Detail}");
            foreach (var c in _liveCoreMap.Cells.Where(c => c.CompactShared)) sb.AppendLine(CultureInfo.InvariantCulture, $"  CPU {c.Cpu.IndexInGroup} · Compact share");
        }
        using var dialog = new DiagnosticsWindow(_language, _palette, _elevated,
            RedactedDiagnosticsExporter.ExportSummary(snap, _lastCompletedTrace, _lastCompletedRawSnapshot, LastStatus()), sb.ToString(), _history, LastStatus(),
            snap.Cpu, _lastTrace, captured =>
            {
                _lastCompletedTrace = captured;
                if (!ReferenceEquals(_snapshot, snap)) return;
                _lastTrace = captured;
                if (!IsDisposed && _snapshot is not null)
                {
                    RenderCoreMap();
                }
            });
        dialog.ShowDialog(this);
    }

    private void AfterApply(ExecutionPlan plan, TransactionApplyResult result, string? backup)
    {
        var record = ChangeRecord.FromResult(plan, result, _boot);
        if (record is null) return;
        _history = new[] { record }.Concat(_history).Take(25).ToArray();
        string error = "";
        try { ChangeHistory.Save(_history); }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            error = L("История не сохранена. ", "History was not saved. ") + ex.Message;
        }
        _lastStatus = L($"↻ Нужна перезагрузка   ·   Применено: {record.Profile} ({result.AppliedCount})",
            $"↻ Restart pending   ·   Applied: {record.Profile} ({result.AppliedCount})");
        _footerBar.Invalidate();
        using var prompt = new RestartPrompt(_theme, _language, result.AppliedCount, backup, error);
        if (prompt.ShowDialog(this) != DialogResult.Yes) return;
        try
        {
            // With a non-zero timeout shutdown.exe implies /f. Never force-close apps.
            using var proc = Process.Start(new ProcessStartInfo(Path.Combine(Environment.SystemDirectory, "shutdown.exe"), "/r /t 0")
                { UseShellExecute = false, CreateNoWindow = true });
            if (proc is null || (proc.WaitForExit(1500) && proc.ExitCode != 0))
                MessageBox.Show(this, L("Перезагрузите Windows вручную.", "Please restart Windows manually."));
        }
        catch (Exception ex) when (ex is System.ComponentModel.Win32Exception or InvalidOperationException)
        {
            MessageBox.Show(this, ex.Message, "Exovance");
        }
    }
}

internal sealed class RestartPrompt : Form
{
    private DpiTheme _theme;
    private bool _ownsTheme;
    private readonly Label _title;
    private readonly TextBox _body;
    private readonly ExovanceButton _later;
    private readonly ExovanceButton _yes;

    internal RestartPrompt(DpiTheme theme, UiLanguage language, int count, string? backup, string error)
    {
        _theme = theme;
        string L(string ru, string en) => language == UiLanguage.Ru ? ru : en;
        Icon = AppIcon.Instance;
        Text = "Exovance · " + L("Применено", "Applied");
        StartPosition = FormStartPosition.CenterParent;
        FormBorderStyle = FormBorderStyle.FixedDialog;
        MaximizeBox = MinimizeBox = false;
        AutoScaleMode = AutoScaleMode.None;
        BackColor = theme.BgSurface;
        ForeColor = theme.TextPrimary;
        _title = new Label { Text = L("↻  Перезагрузить ПК сейчас?", "↻  Restart your PC now?"), AutoSize = true };
        _body = new TextBox
        {
            Text = L($"Записано и проверено изменений: {count}. Для применения настроек перезагрузите Windows. Сохраните открытые документы.",
                $"{count} changes written and verified. Restart Windows for changes to take effect. Save your documents first.") +
                (backup is null ? "" : "\r\n\r\n" + L("Копия: ", "Backup: ") + backup) + "\r\n" + error,
            ReadOnly = true, Multiline = true, BorderStyle = BorderStyle.None, ScrollBars = ScrollBars.Vertical
        };
        _later = new ExovanceButton(theme, L("Нет, позже", "No, later"), ExovanceButtonVariant.PrimaryAccent);
        _yes = new ExovanceButton(theme, L("Да, перезагрузить", "Yes, restart"));
        _later.Click += (_, _) => DialogResult = DialogResult.No;
        _yes.Click += (_, _) => DialogResult = DialogResult.Yes;
        Controls.AddRange([_later, _yes, _title, _body]);
        ActiveControl = _later;
        KeyPreview = true;
        KeyDown += (_, e) => { if (e.KeyCode == Keys.Escape) DialogResult = DialogResult.No; };
        ApplyLayout();
    }

    private void ApplyLayout()
    {
        int P(int n) => _theme.Px(n);
        BackColor = _theme.BgSurface;
        ForeColor = _theme.TextPrimary;
        ClientSize = new Size(P(505), P(260));
        _title.Font = _theme.FontHero;
        _title.ForeColor = _theme.AccentPrimary;
        _title.Location = new Point(P(20), P(18));
        _body.Font = _theme.FontBody;
        _body.ForeColor = _theme.TextPrimary;
        _body.BackColor = _theme.BgSurface;
        _body.Bounds = new Rectangle(P(22), P(61), P(461), P(128));
        _yes.UpdateTheme(_theme);
        _later.UpdateTheme(_theme);
        _yes.SetBounds(P(106), P(202), P(195), P(38));
        _later.SetBounds(P(312), P(202), P(168), P(38));
    }

    protected override void OnDpiChanged(DpiChangedEventArgs e)
    {
        base.OnDpiChanged(e);
        var old = _ownsTheme ? _theme : null;
        _theme = new DpiTheme(e.DeviceDpiNew, _theme.Palette);
        _ownsTheme = true;
        ApplyLayout();
        old?.Dispose();
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        Exovance.Windows.NativeDarkThemeApi.ApplyImmersiveDarkWindowChrome(Handle);
    }

    protected override void Dispose(bool disposing)
    {
        base.Dispose(disposing);
        if (disposing && _ownsTheme) _theme.Dispose();
    }
}
