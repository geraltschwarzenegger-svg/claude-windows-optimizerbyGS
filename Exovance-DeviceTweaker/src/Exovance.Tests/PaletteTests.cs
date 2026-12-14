using System.Drawing;
using Exovance.Core;
using Exovance.UI;
using Xunit;

namespace Exovance.Tests;

[Collection("WinFormsGui")]
public sealed class PaletteTests
{
    [Fact]
    public void VioletIsDefaultAndHardwareCategoriesHaveDistinctReadableAccents()
    {
        using var theme = new DpiTheme(96);
        Assert.Equal(ExovanceColorPalette.MidnightViolet, theme.Palette);
        Assert.True(theme.AccentFill.B > theme.AccentFill.R && theme.AccentFill.R > theme.AccentFill.G);
        var colors = Enum.GetValues<DeviceCategory>().Select(DpiTheme.DeviceAccent).ToArray();
        Assert.Equal(colors.Length, colors.Distinct().Count());
        foreach (var color in colors)
        {
            Assert.True(Contrast(theme.BgCard, color) >= 4.5);
            Assert.True(color.G <= Math.Max(color.B, color.R));
        }
    }

    [Fact]
    public void TextRemainsReadableWhenSelectedHoveredOrPressed()
    {
        foreach (var palette in Enum.GetValues<ExovanceColorPalette>())
        {
            using var theme = new DpiTheme(144, palette);
            foreach (var fill in new[] { theme.AccentFill, theme.AccentFillHover, theme.AccentPrimaryDim })
                Assert.True(Contrast(fill, theme.AccentOnPrimaryText) >= 4.5);
            Assert.True(Contrast(theme.BgSelected, theme.AccentPrimary) >= 4.5);
            Assert.True(Contrast(theme.BgCard, theme.TextMuted) >= 4.5);
            Assert.True(Contrast(theme.BgSelectedStrong, theme.TextPrimary) >= 4.5);
        }
    }

    private static double Contrast(Color a, Color b)
    {
        static double Channel(double value) => value <= 0.04045 ? value / 12.92 : Math.Pow((value + 0.055) / 1.055, 2.4);
        static double Light(Color c) => 0.2126 * Channel(c.R / 255d) + 0.7152 * Channel(c.G / 255d) + 0.0722 * Channel(c.B / 255d);
        return (Math.Max(Light(a), Light(b)) + 0.05) / (Math.Min(Light(a), Light(b)) + 0.05);
    }
}
