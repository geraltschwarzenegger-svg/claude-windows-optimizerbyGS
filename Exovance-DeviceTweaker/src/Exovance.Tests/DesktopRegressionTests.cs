using System.Windows.Forms;
using Exovance.Core;
using Exovance.Diagnostics;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Network;
using Exovance.Diagnostics.Xhci;
using Exovance.Optimization;
using Exovance.UI;
using Xunit;

namespace Exovance.Tests;

[Collection("WinFormsGui")]
public sealed class DesktopRegressionTests
{
    private static IEnumerable<Control> Children(Control parent) =>
        parent.Controls.Cast<Control>().SelectMany(c => Children(c).Prepend(c));

    [Fact]
    public void EmptySearchKeepsAValidFontAfterPaletteChanges()
    {
        using var form = new MainForm();
        var search = Children(form).OfType<TextBox>().Single(b => b.PlaceholderText.Length > 0);
        Assert.NotNull(form.Icon);
        using var bitmap = form.Icon.ToBitmap();
        Assert.True(bitmap.Width >= 16);
        for (int i = 0; i < 10; i++)
        {
            var previous = search.Font;
            form.TogglePalette();
            Assert.NotSame(previous, search.Font);
            Assert.True(search.Font.SizeInPoints > 0);
            Assert.True(TextRenderer.MeasureText(search.PlaceholderText, search.Font).Width > 0);
            foreach (var control in Children(form).Where(c => c is Label or TextBoxBase))
                Assert.True(control.Font.SizeInPoints > 0);
        }
    }

    [Fact]
    public void PopupCheckDoesNotFollowTheHighlightedRow()
    {
        using var theme = new DpiTheme(96);
        using var list = new ExovanceDropdown.DarkPopupListBox(theme, Enum.GetNames<IrqPolicy>(), 4);
        Assert.Equal(4, list.SelectedIndex);
        list.SelectedIndex = 0;
        Assert.Equal(4, list.CommittedIndex);
        Assert.Equal(0, list.SelectedIndex);
    }

    [Fact]
    public void RecognizesNetAdapterCxDescriptionWithoutGuessingFromFileName()
    {
        var result = NetworkDriverClassifier.ClassifyDriverModel(false, ["ndis.sys"], "6.89",
            "PCIe Ethernet Controller NetAdapterCx 2.2 Driver");
        Assert.Equal(NetworkDriverModel.NetAdapterCx, result.Model);
        Assert.Contains("FileDescription", result.Evidence);
        Assert.Equal(NetworkDriverModel.Unknown, NetworkDriverClassifier.ClassifyDriverModel(false, [], null, "Ethernet Controller").Model);
        Assert.Equal(NetworkDriverModel.Virtual, NetworkDriverClassifier.ClassifyDriverModel(true, [], null, "NetAdapterCx").Model);
    }

    [Fact]
    public void InputAndOutputOnOneUsbDeviceAreBothReported()
    {
        var resolved = UsbCompositeDeviceResolver.Resolve(null, "USB Audio Interface", null, "usbccgp", null,
            [new("SWD\\MMDEVAPI\\{0.0.1.0}", null, "Microphone", null, "AudioEndpoint", null),
             new("SWD\\MMDEVAPI\\{0.0.0.0}", null, "Speakers", null, "AudioEndpoint", null)]);
        Assert.Equal(UsbDeviceRole.AudioDuplex, resolved.Role);
        Assert.Equal(UsbDeviceRole.Other, XhciInstanceIdParser.ClassifyUsbDeviceRole("Microsoft USB Device"));
        Assert.Equal(UsbDeviceRole.Microphone, XhciInstanceIdParser.ClassifyUsbDeviceRole("USB Mic"));
    }

    private static readonly CpuTopologySnapshot Cpu = CpuTopologyBuilder.Build(CpuVendor.Intel, "Test",
        Enumerable.Range(0, 8).Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, 0, 0, 0)).ToArray(), null, "Test");

    private static PciDeviceSnapshot Network(int? profile)
    {
        const string id = @"PCI\VEN_10EC&DEV_8168\4&1&0&00E0";
        var nic = new NetworkAdapterSnapshot(id, "{1}", "Test LAN", "nic.sys", "1",
            NetworkDriverModel.NetAdapterCx, "Synthetic", false, null, false,
            new RssState(true, profile, null, null, 2, 2), null, false, [], PowerSavingSupportState.Unsupported,
            MsiCapability.MsiX, true, null, 4, true, 0, 4, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal,
            ClassRegistryPath: "CLASS");
        return new PciDeviceSnapshot(id, "Test LAN", DeviceCategory.Network, GpuClass.Unknown,
            0x10EC, 0x8168, new PciLocationInfo(0, 2, 0, 0), MsiCapability.MsiX, true, null, 4, true,
            [-2, -3], 0, 4, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, PowerSavingSupportState.Unknown, NetworkDetails: nic);
    }

    [Theory]
    [InlineData(6, "Balanced (6)")]
    [InlineData(9, "? (9)")]
    [InlineData(null, "—")]
    public void RssDoesNotSubstituteClosestForBalancedOrUnknown(int? profile, string title)
    {
        using var theme = new DpiTheme(96);
        using var card = new DeviceCardControl(theme, Network(profile), Cpu.Group0Cpus);
        var inputs = Children(card).OfType<ExovanceDropdown>().ToList();
        var profiles = inputs.Single(c => c.Items.Contains("Balanced (6)"));
        var mode = inputs.Single(c => c.Items.Contains("Настроить RSS"));
        Assert.Equal(title, profiles.SelectedItem);
        Assert.Equal(RssEditMode.KeepCurrent, card.GetPendingRssEdit()!.Mode);
        mode.SelectedIndex = 1;
        Assert.Equal(profile == 6 ? 6 : (int?)null, card.GetPendingRssEdit()!.Profile);
        profiles.SelectedIndex = 3;
        Assert.Equal(4, card.GetPendingRssEdit()!.Profile);
        card.RevertToBaseline();
        Assert.Equal(title, profiles.SelectedItem);
        Assert.False(card.HasPendingChanges);
    }

    [Fact]
    public void ReportIncludesGpuAndMarksMissingRssDataWithoutPrintingInstanceIds()
    {
        var nic = Network(6);
        var gpu = nic with { Category = DeviceCategory.Gpu, FriendlyName = "Test GPU", NetworkDetails = null };
        var snapshot = new HardwareSystemSnapshot(DateTimeOffset.UtcNow, Cpu,
            new UsbTopologySnapshot(DateTimeOffset.UtcNow, [], []), [nic.NetworkDetails!], [gpu, nic], new Dictionary<string, StateValue>());
        var text = RedactedDiagnosticsExporter.ExportSummary(snapshot);
        Assert.Contains("Test GPU", text);
        Assert.Contains("IRQ count=2", text);
        Assert.Contains("RSS live: Unavailable", text);
        Assert.Contains("Profile=6", text);
        Assert.DoesNotContain(nic.InstanceId, text);
    }

    [Fact]
    public async Task Refresh_PreservesStagedReservationUntilDiscarded()
    {
        var cpu = Cpu with
        {
            CpuSetTopologyVerified = true,
            LogicalCpus = Cpu.LogicalCpus.Select(c => c with { CpuSetId = (uint)(256 + c.GlobalIndex) }).ToArray()
        };
        var snapshot = new HardwareSystemSnapshot(DateTimeOffset.UtcNow, cpu,
            new UsbTopologySnapshot(DateTimeOffset.UtcNow, [], []), [], [], new Dictionary<string, StateValue>(),
            ReservedCpuSetsProvider.BuildSnapshot(cpu, StateValue.Absent()));
        var scanner = new CountingScanner(snapshot);
        using var form = new MainForm(scanner);
        form.LoadSnapshotIntoUi(snapshot);
        form.ToggleStagedReservedCpu(2);
        Assert.True(form.HasPendingReservation);
        await form.RefreshHardwareAsync();
        Assert.Equal(0, scanner.Calls);
        Assert.True(form.HasPendingReservation);
        form.ResetStagedReservedCpuSets();
        Assert.False(form.HasPendingReservation);
    }

    private sealed class CountingScanner(HardwareSystemSnapshot snapshot) : IHardwareSystemScanner
    {
        public int Calls { get; private set; }
        public HardwareSystemSnapshot Scan()
        {
            Calls++;
            return snapshot;
        }
    }
}
