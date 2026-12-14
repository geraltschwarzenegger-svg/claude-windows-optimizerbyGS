using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.UI;
using Exovance.Windows;
using Xunit;

namespace Exovance.Tests;

[CollectionDefinition("WinFormsGui", DisableParallelization = true)]
public sealed class WinFormsGuiCollectionDefinition;

[Collection("WinFormsGui")]
public sealed class DpiLayoutAndResourceStabilityTests
{
    [Theory]
    [InlineData(96, 1200, 16)]
    [InlineData(120, 1200, 32)]
    [InlineData(144, 1366, 32)]
    [InlineData(192, 1920, 64)]
    [InlineData(288, 3840, 64)]
    public void CpuAffinityGridLayout_ScalesAcrossDpiWithoutOverlapOr8ColCap(int dpi, int widthPx, int cpuCount)
    {
        var raw = new List<RawLogicalCpuDescriptor>();
        for (int i = 0; i < cpuCount; i++)
        {
            raw.Add(new RawLogicalCpuDescriptor(0, i, i / 2, (byte)(i < 16 ? 1 : 0), 0, 24L * 1024 * 1024, 0));
        }
        var topo = CpuTopologyBuilder.Build(CpuVendor.Intel, "Synthetic", raw, null, "Synthetic");

        using var theme = new DpiTheme(dpi);
        var sample = System.Windows.Forms.TextRenderer.MeasureText("CPU 63 LPE", theme.FontMono);
        var layout = CpuAffinityGridLayoutEngine.Compute(topo.Group0Cpus, widthPx, dpi, sample.Width, sample.Height);

        Assert.Equal(cpuCount, layout.Cells.Count);
        Assert.True(layout.TotalWidth > 0 && layout.TotalHeight > 0);
        if (dpi == 96 && widthPx >= 1200 && cpuCount >= 16)
        {
            Assert.True(layout.Columns > 8, "Grid must not be artificially capped at 8 columns on wide windows.");
        }

        // Verify zero cell overlaps
        for (int i = 0; i < layout.Cells.Count; i++)
        {
            for (int j = i + 1; j < layout.Cells.Count; j++)
            {
                Assert.False(layout.Cells[i].Bounds.IntersectsWith(layout.Cells[j].Bounds),
                    $"Cells {i} and {j} overlap at {dpi} DPI.");
            }
        }
    }

    [Fact]
    public void DpiThemeAndGridControl_RepeatedDpiRescaleHasBoundedGdiAndUserHandles()
    {
        int[] dpis = [96, 120, 144, 192, 240, 288];
        var raw = Enumerable.Range(0, 16)
            .Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, 0, 16L * 1024 * 1024, 0))
            .ToList();
        var topo = CpuTopologyBuilder.Build(CpuVendor.Intel, "Synthetic 16T", raw, null, "Synthetic");

        // Phase 1: Saturate WinForms internal static 16-slot FontCache across all DPI tiers
        for (int iter = 0; iter < 30; iter++)
        {
            int dpi = dpis[iter % dpis.Length];
            using var theme = new DpiTheme(dpi);
            using var ctrl = new CpuAffinityGridControl(theme);
            ctrl.Width = 900;
            ctrl.BindTopology(topo.Group0Cpus, 0x1004UL);
            ctrl.UpdateTheme(theme);
            Assert.Equal(16, ctrl.AccessibilityObject.GetChildCount());
        }

        GC.Collect();
        GC.WaitForPendingFinalizers();
        var (gdiBefore, userBefore) = NativeUserAndDpiApi.GetCurrentProcessHandleCounts();

        // Phase 2: Run 200 MORE full DPI-switch + layout + UIA cycles; any real leak would grow by +200..+1200 handles!
        for (int iter = 0; iter < 200; iter++)
        {
            int dpi = dpis[iter % dpis.Length];
            using var theme = new DpiTheme(dpi);
            using var ctrl = new CpuAffinityGridControl(theme);
            ctrl.Width = 900;
            ctrl.BindTopology(topo.Group0Cpus, 0x1004UL);
            ctrl.UpdateTheme(theme);
            Assert.Equal(16, ctrl.AccessibilityObject.GetChildCount());
        }

        GC.Collect();
        GC.WaitForPendingFinalizers();
        var (gdiAfter, userAfter) = NativeUserAndDpiApi.GetCurrentProcessHandleCounts();

        int gdiDelta = (int)gdiAfter - (int)gdiBefore;
        int userDelta = (int)userAfter - (int)userBefore;

        Assert.True(gdiDelta <= 2, $"GDI handle leak detected over 200 cycles: delta={gdiDelta} (before={gdiBefore}, after={gdiAfter})");
        Assert.True(userDelta <= 2, $"USER handle leak detected over 200 cycles: delta={userDelta} (before={userBefore}, after={userAfter})");
    }

    [Fact]
    public void CpuAffinityGridControl_UsesSingleHwndEvenFor64LogicalCpus()
    {
        var raw = Enumerable.Range(0, 64)
            .Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, i / 16, 32L * 1024 * 1024, 0))
            .ToList();
        var topo = CpuTopologyBuilder.Build(CpuVendor.Amd, "Synthetic 64T", raw, null, "Synthetic");

        using var theme = new DpiTheme(144);
        using var ctrl = new CpuAffinityGridControl(theme);
        ctrl.Width = 1200;
        ctrl.BindTopology(topo.Group0Cpus, 0x1004UL);

        // Zero child Controls (1 HWND total instead of 64 CheckBox HWNDs!)
        Assert.Empty(ctrl.Controls);
        Assert.Equal(64, ctrl.AccessibilityObject.GetChildCount());
    }
}
