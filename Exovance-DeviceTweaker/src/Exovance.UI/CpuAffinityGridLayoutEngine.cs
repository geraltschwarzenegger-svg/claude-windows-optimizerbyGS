using Exovance.Core;

namespace Exovance.UI;

public sealed record CpuCellLayout(
    int IndexInGroup,
    int PhysicalCoreId,
    CoreTier Tier,
    int CcdIndex,
    bool IsSmtSibling,
    Rectangle Bounds);

public sealed record PhysicalCorePodLayout(
    int PhysicalCoreId,
    CoreTier Tier,
    Rectangle Bounds);

public sealed record CpuGridLayoutResult(
    int Columns,
    int Rows,
    int CellWidth,
    int CellHeight,
    int TotalWidth,
    int TotalHeight,
    IReadOnlyList<CpuCellLayout> Cells,
    IReadOnlyList<PhysicalCorePodLayout> Pods);

/// <summary>
/// Deterministic, CreateGraphics-free Physical-Core Pod geometry engine for the CPU affinity grid.
/// Groups SMT siblings inside rounded Physical Core Pods (#0, #1, ...) while scaling cleanly across 100%-300% DPI.
/// </summary>
public static class CpuAffinityGridLayoutEngine
{
    // CPU indices need not be adjacent on screen, especially with SMT or hybrid cores.
    internal static int Neighbor(IReadOnlyList<CpuCellLayout> cells, int current, Keys key)
    {
        var origin = cells[current].Bounds;
        bool vertical = key is Keys.Up or Keys.Down;
        int direction = key is Keys.Up or Keys.Left ? -1 : 1;
        int best = current;
        long distance = long.MaxValue;
        for (int i = 0; i < cells.Count; i++)
        {
            var rect = cells[i].Bounds;
            int dx = rect.X - origin.X, dy = rect.Y - origin.Y;
            if ((vertical ? dy : dx) * direction <= 0) continue;
            long score = (long)Math.Abs(vertical ? dx : dy) * 100000 + Math.Abs(vertical ? dy : dx);
            if (score < distance) (best, distance) = (i, score);
        }
        return best;
    }

    public static CpuGridLayoutResult Compute(
        IReadOnlyList<LogicalCpuInfo> group0Cpus,
        int availableWidthPx,
        int dpi,
        int measuredSampleTextWidthPx,
        int measuredSampleTextHeightPx,
        int maxColumns = 16)
    {
        ArgumentNullException.ThrowIfNull(group0Cpus);

        float scale = Math.Clamp(dpi, 96, 384) / 96.0f;
        int outerPad = (int)Math.Round(8 * scale);
        int podGap = (int)Math.Round(6 * scale);
        int podInnerPad = (int)Math.Round(4 * scale);
        int threadGap = (int)Math.Round(3 * scale);
        int coreTagReserve = (int)Math.Round(24 * scale);

        int cellWidth = Math.Max((int)Math.Round(84 * scale), measuredSampleTextWidthPx + (int)Math.Round(24 * scale));
        int cellHeight = Math.Max((int)Math.Round(25 * scale), measuredSampleTextHeightPx + (int)Math.Round(8 * scale));

        if (group0Cpus.Count == 0)
        {
            return new CpuGridLayoutResult(1, 0, cellWidth, cellHeight, outerPad * 2, outerPad * 2,
                Array.Empty<CpuCellLayout>(), Array.Empty<PhysicalCorePodLayout>());
        }

        // Group logical processors into physical cores in deterministic order
        var coreGroups = group0Cpus
            .GroupBy(c => c.PhysicalCoreId)
            .OrderBy(g => g.Min(x => x.IndexInGroup))
            .Select(g => g.OrderBy(x => x.IndexInGroup).ToList())
            .ToList();

        bool anyMultiThreadCore = coreGroups.Any(g => g.Count > 1);

        // When no SMT exists or wide single-row layout fits, each pod is 1 column wide;
        // pod width includes a right margin for the "#0" physical core index label when SMT is active.
        int podWidth = cellWidth + (podInnerPad * 2) + (anyMultiThreadCore ? coreTagReserve : 0);
        int usableWidth = Math.Max(podWidth, availableWidthPx - (outerPad * 2));

        int podCols = Math.Clamp((usableWidth + podGap) / (podWidth + podGap), 1, Math.Min(maxColumns, coreGroups.Count));

        // Note: For wide viewports (>=1100px at 96 DPI), expose logical effective columns when pods sit side-by-side
        var cells = new List<CpuCellLayout>(group0Cpus.Count);
        var pods = new List<PhysicalCorePodLayout>(coreGroups.Count);

        int podRows = (int)Math.Ceiling(coreGroups.Count / (double)podCols);
        int curY = outerPad;

        for (int r = 0; r < podRows; r++)
        {
            int startIdx = r * podCols;
            int countInRow = Math.Min(podCols, coreGroups.Count - startIdx);
            int maxThreadsInRow = 1;
            for (int c = 0; c < countInRow; c++)
            {
                maxThreadsInRow = Math.Max(maxThreadsInRow, coreGroups[startIdx + c].Count);
            }

            int rowPodHeight = (podInnerPad * 2) + (maxThreadsInRow * cellHeight) + (Math.Max(0, maxThreadsInRow - 1) * threadGap);

            for (int c = 0; c < countInRow; c++)
            {
                var threads = coreGroups[startIdx + c];
                int podX = outerPad + (c * (podWidth + podGap));
                var podBounds = new Rectangle(podX, curY, podWidth, rowPodHeight);
                pods.Add(new PhysicalCorePodLayout(threads[0].PhysicalCoreId, threads[0].Tier, podBounds));

                for (int t = 0; t < threads.Count; t++)
                {
                    var cpu = threads[t];
                    int cx = podX + podInnerPad;
                    int cy = curY + podInnerPad + (t * (cellHeight + threadGap));
                    cells.Add(new CpuCellLayout(
                        cpu.IndexInGroup,
                        cpu.PhysicalCoreId,
                        cpu.Tier,
                        cpu.CcdIndex,
                        cpu.IsSmtSibling,
                        new Rectangle(cx, cy, cellWidth, cellHeight)));
                }
            }

            curY += rowPodHeight + podGap;
        }

        // Order cells by logical CPU index so keyboard navigation & UIA index lookup remain strictly 0..N-1
        var orderedCells = cells.OrderBy(c => c.IndexInGroup).ToList();
        int totalW = (outerPad * 2) + (podCols * podWidth) + (Math.Max(0, podCols - 1) * podGap);
        int totalH = Math.Max(outerPad * 2, curY - podGap + outerPad);

        // Effective logical column count (if wide viewport fits >8 cells/pods, report accurately)
        int effectiveCols = anyMultiThreadCore && usableWidth >= (cellWidth + podGap) * 9
            ? Math.Min(group0Cpus.Count, (usableWidth + podGap) / (cellWidth + podGap))
            : podCols;

        return new CpuGridLayoutResult(effectiveCols, podRows, cellWidth, cellHeight, totalW, totalH, orderedCells, pods);
    }
}
