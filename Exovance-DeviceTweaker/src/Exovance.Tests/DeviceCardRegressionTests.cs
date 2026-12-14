using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.UI;
using Xunit;

namespace Exovance.Tests;

[Collection("WinFormsGui")]
public sealed class DeviceCardRegressionTests
{
    private static PciDeviceSnapshot Device => new(
        @"PCI\VEN_10DE&DEV_2882\4&1&0&0008", "GPU", DeviceCategory.Gpu, GpuClass.Discrete,
        0x10DE, 0x2882, new PciLocationInfo(0, 1, 0, 0), MsiCapability.MsiX, true, 3, 8, true,
        [], 0, 4, IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Unknown);

    private static CpuTopologySnapshot Cpu => CpuTopologyBuilder.Build(CpuVendor.Intel, "Test",
        Enumerable.Range(0, 16).Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, 0, 0, 0)).ToArray(), null, "CPU sets");

    [Fact]
    public void MissingCacheSizesDoNotTurnAllIntelCoresIntoLowPowerCores()
    {
        Assert.False(Cpu.HasLowPowerECores);
        Assert.All(Cpu.LogicalCpus, c => Assert.Equal(CoreTier.Homogeneous, c.Tier));
    }

    [Theory]
    [InlineData(96, 680)]
    [InlineData(120, 850)]
    [InlineData(144, 1020)]
    [InlineData(192, 2300)]
    [InlineData(288, 3600)]
    public void DeviceCard_LayoutFitsAndPreservesThreeMessageLimit(int dpi, int width)
    {
        using var theme = new DpiTheme(dpi);
        using var card = new DeviceCardControl(theme, Device, Cpu.Group0Cpus) { Width = width };
        var grid = Assert.Single(card.Controls.OfType<CpuAffinityGridControl>());
        var inputs = card.Controls.OfType<ExovanceDropdown>().ToArray();
        Assert.Equal(3, inputs.Length);
        Assert.All(inputs, input =>
        {
            Assert.True(input.Right <= width);
            Assert.False(input.Bounds.IntersectsWith(grid.Bounds));
        });
        Assert.False(card.HasPendingChanges);
        grid.AffinityMask = 16;
        Assert.True(card.HasPendingChanges);
        Assert.Equal(3, card.GetPendingEdit().MsiLimit);
        card.RevertToBaseline();
        Assert.False(card.HasPendingChanges);
        Assert.Equal(4UL, grid.AffinityMask);
    }

    [Fact]
    public void ReadOnlyGrid_RejectsAccessibilityToggleOnVirtualOrOtherGroupDevice()
    {
        using var theme = new DpiTheme(96);
        foreach (var device in new[] { Device with { InstanceId = @"SWD\WINTUN\{9}" }, Device with { AffinityGroup = 1 } })
        {
            using var card = new DeviceCardControl(theme, device, Cpu.Group0Cpus);
            Assert.True(card.IsReadOnly);
            var grid = Assert.Single(card.Controls.OfType<CpuAffinityGridControl>());
            grid.AccessibilityObject.GetChild(2)!.DoDefaultAction();
            Assert.Equal(4UL, grid.AffinityMask);
            Assert.False(card.HasPendingChanges);
        }
    }

    [Fact]
    public void SwitchingPolicyClearsInactiveCpusAndRestoresOriginalSelection()
    {
        using var theme = new DpiTheme(96);
        using var card = new DeviceCardControl(theme, Device, Cpu.Group0Cpus);
        var selector = card.Controls.OfType<ExovanceDropdown>().Single(d => d.SelectedItem is IrqPolicy);
        selector.SelectedItem = IrqPolicy.MachineDefault;
        Assert.Null(card.GetPendingEdit().AffinityMask);
        Assert.True(card.HasPendingChanges);
        selector.SelectedItem = IrqPolicy.SpecifiedProcessors;
        Assert.Equal(4UL, card.GetPendingEdit().AffinityMask);
        Assert.False(card.HasPendingChanges);
    }
}
