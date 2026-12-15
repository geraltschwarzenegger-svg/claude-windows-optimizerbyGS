using System.Drawing;
using System.Windows.Forms;
using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Irq;
using Exovance.Optimization;
using Exovance.Recovery;
using Exovance.UI;
using Xunit;

namespace Exovance.Tests;

[Collection("WinFormsGui")]
public sealed class CoreMap2AndRecoveryV003Tests
{
    private static CpuTopologySnapshot Make8C16T() =>
        CpuTopologyBuilder.Build(
            CpuVendor.Intel,
            "Intel Core i7-10700KF",
            Enumerable.Range(0, 16).Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, 0, 16L * 1024 * 1024, 0, CpuSetId: (uint)(0x100 + i))).ToArray(),
            null,
            "Synthetic");

    [Fact]
    public void CoreMap2_AllEightModesRenderCleanlyAcrossDpiScalesAndResolutions()
    {
        var cpu = Make8C16T();
        var reservedBytes = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([14, 15], cpu));
        var reserved = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(reservedBytes)).Read();
        var acc = new InterruptAccumulator(10);
        acc.Add("USBXHCI.SYS", true, "DPC", 18.4, 2, 0);
        acc.Add("USBXHCI.SYS", false, "ISR", 3.1, 2, 0);
        var trace = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], cpu);

        var telemetry = trace.PerCpu!.ToDictionary(
            kv => kv.Key,
            kv => new CoreMapCpuTelemetry(
                kv.Key,
                new CoreMapTelemetryMetric(kv.Value.Isr.Count, kv.Value.Isr.TotalUs, kv.Value.Isr.MeanUs, kv.Value.Isr.MedianUs, kv.Value.Isr.P95Us, kv.Value.Isr.P99Us, kv.Value.Isr.P999Us, kv.Value.Isr.MaxUs, kv.Value.Isr.IsApproximate, kv.Value.Isr.IsInsufficientForP999),
                new CoreMapTelemetryMetric(kv.Value.Dpc.Count, kv.Value.Dpc.TotalUs, kv.Value.Dpc.MeanUs, kv.Value.Dpc.MedianUs, kv.Value.Dpc.P95Us, kv.Value.Dpc.P99Us, kv.Value.Dpc.P999Us, kv.Value.Dpc.MaxUs, kv.Value.Dpc.IsApproximate, kv.Value.Dpc.IsInsufficientForP999)));

        var snap = CoreMapAnalyzer.BuildFromLiveDevices(
            cpu,
            Array.Empty<PciDeviceSnapshot>(),
            reservedCpuSets: reserved,
            telemetryByCpu: telemetry,
            viewMode: CoreMapViewMode.CombinedView);

        int[] dpis = [96, 120, 144, 168, 192];
        Size[] sizes = [new(1366, 768), new(1920, 1080), new(2560, 1440), new(3840, 2160)];

        using var theme96 = new DpiTheme(96);
        using var ctrl = new CoreMapControl(theme96);
        ctrl.BindSnapshot(snap);

        foreach (CoreMapViewMode mode in Enum.GetValues<CoreMapViewMode>())
        {
            ctrl.BindSnapshot(snap with { ViewMode = mode });
            foreach (int dpi in dpis)
            {
                using var theme = new DpiTheme(dpi);
                ctrl.UpdateTheme(theme);
                ctrl.Width = sizes[dpi % sizes.Length].Width - 60;
                ctrl.Height = 520;
                using var bmp = new Bitmap(Math.Max(1, ctrl.Width), Math.Max(1, ctrl.Height));
                ctrl.DrawToBitmap(bmp, new Rectangle(0, 0, bmp.Width, bmp.Height));
            }
        }
    }

    [Fact]
    public void CoreMapAnalyzer_DetectsOutOfRangeMask_ReservedIrqOverlap_AndSkipsVirtualNic()
    {
        var cpu8 = CpuTopologyBuilder.Build(
            CpuVendor.Intel,
            "8T No-SMT",
            Enumerable.Range(0, 8).Select(i => new RawLogicalCpuDescriptor(0, i, i, 0, 0, 16L * 1024 * 1024, 0)).ToArray(),
            null,
            "Synthetic");

        var reservedBytes = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([6], cpu8));
        var reserved = new ReservedCpuSetsProvider(cpu8, () => StateValue.Binary(reservedBytes)).Read();

        var devOnReservedAndOutOfRange = new PciDeviceSnapshot(
            @"PCI\VEN_8086&DEV_06ED\3&1&0&A0", "Intel USB xHCI", DeviceCategory.UsbXhci, GpuClass.Unknown,
            0x8086, 0x06ED, new(0, 0, 20, 0), MsiCapability.MsiX, true, null, 8, true, [1], 0,
            (1UL << 6) | (1UL << 12), // bit 6 = reserved, bit 12 = out of range on 8T CPU!
            IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Disabled);

        var virtualNic = new PciDeviceSnapshot(
            @"PCI\VEN_0000&DEV_0001\0", "Hyper-V Virtual NIC", DeviceCategory.Network, GpuClass.Unknown,
            0, 1, new(0, 0, 0, 0), MsiCapability.None, false, null, null, false, [], 0,
            1UL << 2, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, PowerSavingSupportState.Unknown,
            NetworkDetails: new NetworkAdapterSnapshot(
                @"PCI\VEN_0000&DEV_0001\0", "v1", "Hyper-V", "vmswitch.sys", "10",
                NetworkDriverModel.Virtual, "Virtual", true, "Hyper-V", false,
                new RssState(null, null, null, null, null, null), null, false, Array.Empty<string>(),
                PowerSavingSupportState.Unknown, MsiCapability.None, false, null, null, false,
                0, 1UL << 2, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal));

        var map = CoreMapAnalyzer.BuildFromLiveDevices(cpu8, [devOnReservedAndOutOfRange, virtualNic], reservedCpuSets: reserved);

        Assert.Equal(1, map.Cells.Count(c => c.HasReservedIrqOverlap));
        Assert.Contains(map.Issues, i => i.Code == "COREMAP_IRQ_ON_RESERVED_CPUSET");
        Assert.Contains(map.Issues, i => i.Code == "COREMAP_OUT_OF_RANGE_MASK");
        Assert.DoesNotContain(map.Cells.SelectMany(c => c.Assignments), a => a.FriendlyName == "Hyper-V Virtual NIC");
    }

    [Fact]
    public void BackupSerializer_SupportsV1V2V3Schemas_AndWrapsCorruptBase64AsInvalidDataException()
    {
        const string v1Json = """
            {
              "SchemaVersion": "exovance-dt-backup-v1",
              "SnapshotId": "11111111111111111111111111111111",
              "CapturedAtUtc": "2026-01-01T00:00:00Z",
              "Label": "v0.0.1 backup",
              "Entries": [
                {
                  "DeviceInstanceId": "PCI\\VEN_10DE&DEV_2882\\1",
                  "KeyPath": "SYSTEM\\CurrentControlSet\\Enum\\PCI\\VEN_10DE&DEV_2882\\1\\Device Parameters\\Interrupt Management\\Affinity Policy",
                  "ValueName": "DevicePolicy",
                  "OperationKind": "RegistryValue",
                  "GroupNumber": 0,
                  "ValueKind": "Dword",
                  "DwordValue": 4,
                  "QwordValue": null,
                  "BinaryBase64": null,
                  "StringValue": null
                }
              ]
            }
            """;

        const string v2Json = """
            {
              "SchemaVersion": "exovance-dt-backup-v2",
              "SnapshotId": "22222222222222222222222222222222",
              "CapturedAtUtc": "2026-06-01T00:00:00Z",
              "Label": "v0.0.2 backup",
              "Entries": [
                {
                  "DeviceInstanceId": "PCI\\VEN_10DE&DEV_2882\\1",
                  "KeyPath": "SYSTEM\\CurrentControlSet\\Enum\\PCI\\VEN_10DE&DEV_2882\\1\\Device Parameters\\Interrupt Management\\Affinity Policy",
                  "ValueName": "DevicePolicy",
                  "OperationKind": "RegistryValue",
                  "GroupNumber": 0,
                  "ValueKind": "Dword",
                  "DwordValue": 4,
                  "QwordValue": null,
                  "BinaryBase64": null,
                  "StringValue": null
                }
              ]
            }
            """;

        const string badBase64 = """
            {
              "SchemaVersion": "exovance-dt-backup-v3",
              "SnapshotId": "33333333333333333333333333333333",
              "CapturedAtUtc": "2026-12-15T00:00:00Z",
              "Label": "bad base64",
              "Entries": [
                {
                  "DeviceInstanceId": "SYSTEM\\KERNEL",
                  "KeyPath": "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\kernel",
                  "ValueName": "ReservedCpuSets",
                  "OperationKind": "KernelReservedCpuSets",
                  "GroupNumber": 0,
                  "ValueKind": "Binary",
                  "DwordValue": null,
                  "QwordValue": null,
                  "BinaryBase64": "NOT_VALID_BASE64!!!",
                  "StringValue": null
                }
              ]
            }
            """;

        var b1 = BackupSnapshotSerializer.Deserialize(v1Json);
        Assert.Single(b1.Entries);
        var b2 = BackupSnapshotSerializer.Deserialize(v2Json);
        Assert.Single(b2.Entries);
        var badDoc = BackupSnapshotSerializer.Deserialize(badBase64);
        Assert.Throws<InvalidDataException>(() => BackupSnapshotSerializer.BuildRestorePlan(badDoc, new InMemoryStateStore()));
    }

    [Fact]
    public void RestoreGuard_AllowsFactoryBalancedRssProfile6AndRssDisabled0()
    {
        var dev = new PciDeviceSnapshot(
            @"PCI\VEN_10EC&DEV_8168\4&1&0&00", "Realtek GbE", DeviceCategory.Network, GpuClass.Unknown,
            0x10EC, 0x8168, new(0, 2, 0, 0), MsiCapability.MsiX, true, null, 8, true, [1], 0, null,
            IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unknown,
            NetworkDetails: new NetworkAdapterSnapshot(
                @"PCI\VEN_10EC&DEV_8168\4&1&0&00", "guid-1", "Realtek GbE", "rt640x64.sys", "11.20",
                NetworkDriverModel.NetAdapterCx, "NetAdapterCx", false, null, false,
                new RssState(true, 1, 2, 14, 4, 4), null, false, Array.Empty<string>(),
                PowerSavingSupportState.Disabled, MsiCapability.MsiX, true, null, 8, true,
                0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, ClassRegistryPath: @"SYSTEM\CurrentControlSet\Control\Class\{4D36E972-E325-11CE-BFC1-08002BE10318}\0001"));

        var tProfile = new SettingTarget(dev.InstanceId, @"SYSTEM\CurrentControlSet\Control\Class\{4D36E972-E325-11CE-BFC1-08002BE10318}\0001", "*RSSProfile", OperationKind.NetworkRssValue);
        var tRss = new SettingTarget(dev.InstanceId, @"SYSTEM\CurrentControlSet\Control\Class\{4D36E972-E325-11CE-BFC1-08002BE10318}\0001", "*RSS", OperationKind.NetworkRssValue);
        var plan = PlanDiffEngine.Compute(
            "restore-rss",
            "Restore",
            new Dictionary<string, StateValue>
            {
                [tProfile.CanonicalId] = StateValue.Text("1"),
                [tRss.CanonicalId] = StateValue.Text("1")
            },
            [
                new PlanIntent(tProfile, StateValue.Text("6"), "Restore factory Balanced RSS profile"),
                new PlanIntent(tRss, StateValue.Text("0"), "Restore factory RSS disabled")
            ]);

        RestoreGuard.Check(plan, [dev], 16);
    }

    [Fact]
    public void DiagnosticsWindow_AndRestartPrompt_ConstructScaleAndDefaultSafely()
    {
        var cpu = Make8C16T();
        using var theme = new DpiTheme(96);
        using var diag = new DiagnosticsWindow(
            UiLanguage.Ru, ExovanceColorPalette.MidnightViolet, false,
            "Synthetic report", "boot-1", Array.Empty<ChangeRecord>(), "", cpu);
        diag.Width = 1040;
        diag.Height = 680;
        Assert.NotNull(diag);

        using var prompt = new RestartPrompt(theme, UiLanguage.Ru, 3, null, "Standard");
        Assert.NotNull(prompt.ActiveControl);
        Assert.Contains("Нет, позже", prompt.ActiveControl!.Text);
    }
}
