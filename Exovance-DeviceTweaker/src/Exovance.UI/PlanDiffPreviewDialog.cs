using System.Diagnostics;
using Exovance.Core;
using Exovance.Recovery;
using Exovance.Windows;

namespace Exovance.UI;

/// <summary>
/// Immersive dark PerMonitorV2 PlanDiff Preview &amp; Transactional Apply dialog.
/// Uses ExovanceDarkListView, ExovanceToggle, ExovanceButton, and DWM dark titlebar.
/// </summary>
public sealed class PlanDiffPreviewDialog : Form
{
    private DpiTheme _theme;
    private readonly ExecutionPlan _plan;
    private readonly IStateStore _store;
    private readonly bool _isElevated;
    private readonly string _topologySummary;
    private readonly IReadOnlyList<string> _warnings;

    private readonly ExovanceDarkListView _diffList;
    private readonly ExovanceToggle _tglBackup;
    private readonly ExovanceButton _btnApply;
    private readonly ExovanceButton _btnRestartAdmin;
    private readonly ExovanceButton _btnCancel;

    public TransactionApplyResult? ApplyResult { get; private set; }
    public string? SavedBackupPath { get; private set; }

    public PlanDiffPreviewDialog(
        ExecutionPlan plan,
        IStateStore store,
        bool isElevated,
        string topologySummary,
        IReadOnlyList<string>? warnings = null)
    {
        _plan = plan ?? throw new ArgumentNullException(nameof(plan));
        _store = store ?? throw new ArgumentNullException(nameof(store));
        _isElevated = isElevated;
        _topologySummary = topologySummary ?? string.Empty;
        _warnings = warnings ?? Array.Empty<string>();

        AutoScaleMode = AutoScaleMode.None;
        _theme = new DpiTheme(DeviceDpi);

        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.UserPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.ResizeRedraw, true);
        Text = $"Exovance PlanDiff Preview — {_plan.ProfileName}";
        StartPosition = FormStartPosition.CenterParent;

        _diffList = new ExovanceDarkListView(_theme);
        _diffList.Columns.Add("ACTION", 95);
        _diffList.Columns.Add("DEVICE INSTANCE", 240);
        _diffList.Columns.Add("SETTING", 150);
        _diffList.Columns.Add("CURRENT", 130);
        _diffList.Columns.Add("PROPOSED", 130);
        _diffList.Columns.Add("ENGINEERING REASON", 275);

        _tglBackup = new ExovanceToggle(_theme, initialChecked: true)
        {
            OnText = "Auto-Backup JSON Before Apply",
            OffText = "Skip Pre-Apply Backup"
        };

        _btnApply = new ExovanceButton(
            _theme,
            _plan.HasWork ? $"APPLY {_plan.ActualChangesCount} CHANGE(S)" : "0 WRITES NEEDED",
            ExovanceButtonVariant.PrimaryAccent)
        {
            Enabled = _plan.HasWork && _plan.BlockedCount == 0 && _isElevated
        };
        _btnApply.Click += async (_, _) => await ExecuteTransactionalApplyAsync();

        _btnRestartAdmin = new ExovanceButton(_theme, "ELEVATE AS ADMIN", ExovanceButtonVariant.Warning)
        {
            Visible = !_isElevated && _plan.HasWork
        };
        _btnRestartAdmin.Click += (_, _) => TryRestartAsAdmin();

        _btnCancel = new ExovanceButton(_theme, "CLOSE");
        _btnCancel.Click += (_, _) => { DialogResult = DialogResult.Cancel; Close(); };

        Controls.AddRange([_diffList, _tglBackup, _btnApply, _btnRestartAdmin, _btnCancel]);

        MinimumSize = new Size(800, 520);
        Size = new Size(_theme.Px(1040), _theme.Px(650));
        PopulateDiff();
        ApplyThemeAndLayout();
    }

    protected override void OnHandleCreated(EventArgs e)
    {
        base.OnHandleCreated(e);
        NativeDarkThemeApi.ApplyImmersiveDarkWindowChrome(Handle);
    }

    private void PopulateDiff()
    {
        _diffList.BeginUpdate();
        try
        {
            _diffList.Items.Clear();
            foreach (var entry in _plan.Entries.OrderByDescending(e => e.RequiresWrite).ThenBy(e => e.Target.DeviceInstanceId, StringComparer.Ordinal))
            {
                var item = new ListViewItem([
                    entry.Kind.ToString().ToUpperInvariant(),
                    entry.Target.DeviceInstanceId,
                    entry.Target.ValueName,
                    entry.Current.FormatDisplay(),
                    entry.Proposed.FormatDisplay(),
                    entry.Reason
                ]);

                item.ForeColor = entry.Kind switch
                {
                    PlanChangeKind.Create or PlanChangeKind.Update => _theme.AccentPrimary,
                    PlanChangeKind.Delete => _theme.StatusWarn,
                    PlanChangeKind.BlockedUnknownCurrent => _theme.StatusCritical,
                    _ => _theme.TextMuted
                };
                _diffList.Items.Add(item);
            }
        }
        finally
        {
            _diffList.EndUpdate();
        }
    }

    private async Task ExecuteTransactionalApplyAsync()
    {
        _btnApply.Enabled = false;
        _btnCancel.Enabled = false;
        try
        {
            if (_tglBackup.Checked)
            {
                var targets = _plan.Entries.Where(e => e.RequiresWrite).Select(e => e.Target).ToList();
                var backupDoc = BackupSnapshotSerializer.Capture($"AutoPreApply-{_plan.ProfileName}", targets, _store);
                var backupDir = Path.Combine(AppContext.BaseDirectory, "backups");
                Directory.CreateDirectory(backupDir);
                var file = Path.Combine(backupDir, $"exovance-backup-{DateTime.UtcNow:yyyyMMdd-HHmmss}-{backupDoc.SnapshotId[..8]}.json");
                await File.WriteAllTextAsync(file, BackupSnapshotSerializer.Serialize(backupDoc));
                SavedBackupPath = file;
            }

            var result = await Task.Run(() => new TransactionalApplier(_store).Apply(_plan));
            ApplyResult = result;

            string summary = result.Status switch
            {
                ApplyStatus.Succeeded =>
                    $"Successfully applied and readback-verified {result.AppliedCount} change(s).\nNoOp skipped: {result.NoOpCount}." +
                    (SavedBackupPath is not null ? $"\nBackup saved: {SavedBackupPath}" : string.Empty) +
                    "\n\nReboot Windows for PCI IRQ / MSI registry changes to take full effect.",
                ApplyStatus.NoChangesNeeded => "System is already aligned with this plan (0 writes performed).",
                ApplyStatus.StaleBaselineConflict =>
                    $"ABORTED BEFORE ANY WRITE (Stale Baseline).\n{result.FailureMessage}\nRefresh hardware state and review the updated diff.",
                ApplyStatus.RolledBackAfterFailure =>
                    $"WRITE FAILED — AUTOMATIC ROLLBACK SUCCEEDED.\nCause: {result.FailureMessage}\nAll {result.RollbackSteps.Count} prior step(s) were restored cleanly.",
                _ => $"APPLY ERROR: {result.Status}\n{result.FailureMessage}"
            };

            MessageBox.Show(
                this,
                summary,
                "Exovance Transactional Apply",
                MessageBoxButtons.OK,
                result.Status is ApplyStatus.Succeeded or ApplyStatus.NoChangesNeeded ? MessageBoxIcon.Information : MessageBoxIcon.Warning);

            if (result.Status == ApplyStatus.Succeeded)
            {
                DialogResult = DialogResult.OK;
                Close();
            }
        }
        catch (Exception ex)
        {
            MessageBox.Show(this, $"Unexpected apply error: {ex.Message}", "Exovance Error", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
        finally
        {
            _btnCancel.Enabled = true;
            _btnApply.Enabled = _plan.HasWork && _plan.BlockedCount == 0 && _isElevated;
        }
    }

    private static void TryRestartAsAdmin()
    {
        try
        {
            var exePath = Environment.ProcessPath;
            if (string.IsNullOrWhiteSpace(exePath)) return;
            Process.Start(new ProcessStartInfo(exePath)
            {
                UseShellExecute = true,
                Verb = "runas"
            });
            Application.Exit();
        }
        catch
        {
            // User declined UAC prompt
        }
    }

    private void ApplyThemeAndLayout()
    {
        SuspendLayout();
        try
        {
            BackColor = _theme.BgRoot;
            ForeColor = _theme.TextPrimary;

            int pad = _theme.Px(18);
            int usableW = Math.Max(_theme.Px(640), ClientSize.Width - (pad * 2));
            int headerBlockH = _theme.Px(_warnings.Count > 0 || !_isElevated ? 84 : 66);
            int footerH = _theme.Px(54);
            int listH = Math.Max(_theme.Px(180), ClientSize.Height - headerBlockH - footerH - pad);

            _diffList.UpdateTheme(_theme);
            _diffList.SetBounds(pad, headerBlockH, usableW, listH);

            int fy = _diffList.Bottom + _theme.Px(12);
            _tglBackup.UpdateTheme(_theme);
            _tglBackup.SetBounds(pad, fy + _theme.Px(4), _theme.Px(280), _theme.Px(26));

            _btnCancel.UpdateTheme(_theme);
            _btnCancel.SetBounds(ClientSize.Width - pad - _theme.Px(104), fy, _theme.Px(104), _theme.Px(34));

            _btnApply.UpdateTheme(_theme);
            _btnApply.SetBounds(_btnCancel.Left - _theme.Px(10) - _theme.Px(215), fy, _theme.Px(215), _theme.Px(34));

            _btnRestartAdmin.UpdateTheme(_theme);
            _btnRestartAdmin.SetBounds(_btnApply.Left - _theme.Px(10) - _theme.Px(170), fy, _theme.Px(170), _theme.Px(34));
            Invalidate();
        }
        finally
        {
            ResumeLayout(performLayout: true);
        }
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        var g = e.Graphics;
        g.Clear(_theme.BgRoot);

        int pad = _theme.Px(18);
        TextRenderer.DrawText(
            g,
            $"PLANDIFF PREVIEW  •  {_plan.ProfileName.ToUpperInvariant()}",
            _theme.FontHero,
            new Point(pad, _theme.Px(12)),
            _theme.AccentPrimary,
            TextFormatFlags.NoPrefix);

        int bx = ClientSize.Width - pad;
        void RightPill(string txt, Color fg, Color bg, Color brd)
        {
            int w = TextRenderer.MeasureText(txt, _theme.FontBadge).Width + _theme.Px(14);
            bx -= w;
            _theme.DrawPillBadge(g, txt, bx, _theme.Px(14), fg, bg, brd);
            bx -= _theme.Px(6);
        }

        if (_plan.BlockedCount > 0) RightPill($"BLOCKED: {_plan.BlockedCount}", _theme.StatusCritical, Color.FromArgb(40, 14, 18), _theme.StatusCritical);
        RightPill($"NO-OP: {_plan.NoOpCount}", _theme.TextSecondary, _theme.BgCard, _theme.BorderSubtle);
        RightPill($"WRITES: {_plan.ActualChangesCount}", _theme.AccentPrimary, _theme.BgSelected, _theme.AccentPrimary);

        string sub = _topologySummary;
        if (!_isElevated && _plan.HasWork) sub += "   •   ⚠ Read-Only Mode (Elevate as Administrator to write)";
        if (_warnings.Count > 0) sub += "   •   " + string.Join(" | ", _warnings);

        var subRect = new Rectangle(pad, _theme.Px(40), ClientSize.Width - (pad * 2), _theme.Px(22));
        TextRenderer.DrawText(g, sub, _theme.FontSmall, subRect, !_isElevated && _plan.HasWork ? _theme.StatusWarn : _theme.TextSecondary,
            TextFormatFlags.Left | TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
    }

    protected override void OnResize(EventArgs e)
    {
        base.OnResize(e);
        if (_theme is not null && _diffList is not null)
        {
            ApplyThemeAndLayout();
        }
    }

    protected override void OnDpiChanged(DpiChangedEventArgs e)
    {
        base.OnDpiChanged(e);
        var old = _theme;
        _theme = new DpiTheme(e.DeviceDpiNew);
        ApplyThemeAndLayout();
        old.Dispose();
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            _theme.Dispose();
        }
        base.Dispose(disposing);
    }
}
