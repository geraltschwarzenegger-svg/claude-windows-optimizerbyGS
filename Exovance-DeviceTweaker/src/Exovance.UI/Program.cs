using Exovance.Diagnostics;

namespace Exovance.UI;

/// <summary>
/// Entry point for Exovance Device Tweaker 0.0.3 (.NET 10 x64 WinForms native application).
/// </summary>
internal static class Program
{
    [STAThread]
    private static int Main(string[] args)
    {
        if (args.Any(a => a.Equals("--diagnose-readonly", StringComparison.OrdinalIgnoreCase)))
        {
            var scanner = new WindowsHardwareSystemScanner();
            var snap = scanner.Scan();
            var report = RedactedDiagnosticsExporter.ExportSummary(snap);
            var outIdx = Array.FindIndex(args, a => a.Equals("--out", StringComparison.OrdinalIgnoreCase));
            if (outIdx >= 0 && outIdx + 1 < args.Length)
            {
                File.WriteAllText(args[outIdx + 1], report, System.Text.Encoding.UTF8);
            }
            else
            {
                Console.OutputEncoding = System.Text.Encoding.UTF8;
                Console.WriteLine(report);
            }
            return 0;
        }

        Application.SetHighDpiMode(HighDpiMode.PerMonitorV2);
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);

        var previewIdx = Array.FindIndex(args, a => a.Equals("--render-preview", StringComparison.OrdinalIgnoreCase));
        if (previewIdx >= 0 && previewIdx + 1 < args.Length)
        {
            using var previewForm = new MainForm();
            previewForm.ExportVisualPreviewSnapshots(args[previewIdx + 1]);
            return 0;
        }

        using var form = new MainForm();
        Application.Run(form);
        return 0;
    }
}
