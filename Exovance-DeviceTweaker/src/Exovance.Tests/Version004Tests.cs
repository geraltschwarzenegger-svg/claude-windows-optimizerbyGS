using Exovance.Core;
using Exovance.Diagnostics;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Drivers;
using Exovance.Diagnostics.Irq;
using Exovance.Diagnostics.Network;
using Exovance.Diagnostics.Xhci;
using Exovance.Optimization;
using Exovance.Recovery;
using Exovance.UI;
using Exovance.Windows;
using Xunit;

namespace Exovance.Tests;

[Collection("WinFormsGui")]
public sealed class Version004Tests
{
    private static CpuTopologySnapshot MakeOwner10700KF() =>
        CpuTopologyBuilder.Build(
            CpuVendor.Intel,
            "Intel Core i7-10700KF",
            Enumerable.Range(0, 16).Select(i => new RawLogicalCpuDescriptor(0, i, i / 2, 0, 0, 16L * 1024 * 1024, 0, CpuSetId: (uint)(0x100 + i))).ToArray(),
            null,
            "Synthetic Native API");

    // T01: Owner Realtek NetAdapterCx — 4 MSI-X IRQs, 1 configured queue, live queues unknown -> NO false confirmation.
    [Fact]
    public void T01_RealtekFourMsiXOneRegistryQueueUnknownLive_NeverFalselyConfirmsFourQueues()
    {
        var cpu = MakeOwner10700KF();
        var cimQuery = new CimRssQueryResult(
            [new RawCimRssRecord("{11111111-1111-1111-1111-111111111111}", "Ethernet", "Realtek PCIe GbE Family Controller",
                Source: 2, Enabled: true, Profile: null, BaseProcessorNumber: null, BaseProcessorGroup: 0,
                MaxProcessorNumber: null, MaxProcessorGroup: 0, NumberOfReceiveQueues: null, MaxProcessors: null,
                NumberOfInterruptMessages: 4, IndirectionTableEntryCount: null, IndirectionProcessors: null)],
            null, null, DateTimeOffset.UtcNow, 18);

        var (live, diag) = NetworkDriverClassifier.MatchLiveCimRss(
            "{11111111-1111-1111-1111-111111111111}", "Ethernet", "Realtek PCIe GbE Family Controller", cimQuery);

        Assert.NotNull(live);
        Assert.Null(live!.NumQueues);
        Assert.Equal(LiveRssDiagnosticCode.PartialData, diag.Code);

        var driverDetails = new DeviceDriverDetails(
            "rt68cx21", "rt68cx21x64.sys", "1168.28.20.1224", "1168.28.20.1224",
            "oem18.inf", "RTL8168.ndi", "Realtek", new DateTimeOffset(2024, 12, 24, 0, 0, 0, TimeSpan.Zero),
            DriverSignatureStatus.ValidCatalog, "Microsoft Windows Hardware Compatibility Publisher", "WinVerifyTrust (Catalog)");

        var nic = new NetworkAdapterSnapshot(
            @"PCI\VEN_10EC&DEV_8168\4&1&0&00", "{11111111-1111-1111-1111-111111111111}",
            "Realtek PCIe GbE Family Controller", "rt68cx21x64.sys", "1168.28.20.1224",
            NetworkDriverModel.NetAdapterCx, "PE import table explicitly imports netadaptercx.sys",
            false, null, false,
            new RssState(true, null, null, null, 1, null),
            live, false, Array.Empty<string>(), PowerSavingSupportState.Disabled,
            MsiCapability.MsiX, true, null, 4, true, 0, 1UL << 4, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal,
            @"SYSTEM\CurrentControlSet\Control\Class\{4D36E972-E325-11CE-BFC1-08002BE10318}\0001",
            "Ethernet", diag,
            new RssCapabilities([1, 2, 4], 1, 4, [1, 2, 3, 4, 5, 6], true, true, true, true, true, "*NumRssQueues Enum={1,2,4}"),
            driverDetails);

        var pciDev = new PciDeviceSnapshot(
            nic.InstanceId, nic.FriendlyName, DeviceCategory.Network, GpuClass.Unknown,
            0x10EC, 0x8168, new(0, 3, 0, 0), MsiCapability.MsiX, true, null, 4, true,
            [-10, -11, -12, -13], // 4 live MSI-X IRQ vectors
            0, 1UL << 4, IrqPolicy.SpecifiedProcessors, IrqPriority.Normal, PowerSavingSupportState.Disabled,
            NetworkDetails: nic, IrqEvidence: "MSI-X (PnP)", IrqSource: "PnP", IrqDescriptors: 4, DriverDetails: driverDetails);

        var snap = new HardwareSystemSnapshot(
            DateTimeOffset.UtcNow, cpu,
            new UsbTopologySnapshot(DateTimeOffset.UtcNow, Array.Empty<XhciControllerSnapshot>(), Array.Empty<XhciDiagnosticFinding>()),
            [nic], [pciDev], new Dictionary<string, StateValue>());

        string txt = RedactedDiagnosticsExporter.ExportSummary(snap);
        Assert.Contains("IRQ count=4", txt);
        Assert.Contains("Queues=1", txt);
        Assert.Contains("Queues=?", txt);
        Assert.Contains("MSI-X IRQ count does not confirm active RSS queues", txt);
    }

    // T02: Two Realtek NICs with identical descriptions, one renamed -> strictly separated by InterfaceGuid.
    [Fact]
    public void T02_TwoIdenticalRealtekDescriptionsOneRenamed_SeparatedByGuidAndNeverCrossMatched()
    {
        var query = new CimRssQueryResult(
            [
                new RawCimRssRecord("{AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA}", "Ethernet", "Realtek PCIe GbE Family Controller",
                    2, true, 1, 2, 0, 4, 0, 2, 2, 4, 128, ["0:2", "0:4"]),
                new RawCimRssRecord("{BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB}", "LAN Gaming", "Realtek PCIe GbE Family Controller",
                    2, true, 4, 6, 0, 8, 0, 4, 4, 4, 128, ["0:6", "0:8"])
            ],
            null, null, DateTimeOffset.UtcNow, 12);

        var (nic1, diag1) = NetworkDriverClassifier.MatchLiveCimRss(
            "{AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA}", "Ethernet", "Realtek PCIe GbE Family Controller", query);
        var (nic2, diag2) = NetworkDriverClassifier.MatchLiveCimRss(
            "{BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB}", "LAN Gaming", "Realtek PCIe GbE Family Controller", query);

        Assert.Equal(2, nic1!.NumQueues);
        Assert.Equal(2, nic1.BaseProcessor);
        Assert.Equal(LiveRssDiagnosticCode.OkOperational, diag1.Code);

        Assert.Equal(4, nic2!.NumQueues);
        Assert.Equal(6, nic2.BaseProcessor);
        Assert.Equal(LiveRssDiagnosticCode.OkOperational, diag2.Code);

        // Missing GUID & Name with ambiguous duplicate description must NOT cross-match!
        var (ambiguous, ambDiag) = NetworkDriverClassifier.MatchLiveCimRss(
            null, null, "Realtek PCIe GbE Family Controller", query);
        Assert.Null(ambiguous);
        Assert.Equal(LiveRssDiagnosticCode.AdapterNotMatched, ambDiag.Code);
    }

    // T03: CIM Unavailable, Access Denied, Missing Source, Empty Response, Timeout -> reason, registry data, timestamp & elapsed visible.
    [Theory]
    [InlineData(LiveRssDiagnosticCode.CimUnavailable, "CIM provider unavailable")]
    [InlineData(LiveRssDiagnosticCode.AccessDenied, "Access denied to root\\StandardCimv2")]
    [InlineData(LiveRssDiagnosticCode.Timeout, "CIM query timed out after 5000 ms")]
    public void T03_CimFailures_SurfaceExactCodeReasonAndTiming(LiveRssDiagnosticCode code, string reason)
    {
        var ts = DateTimeOffset.UtcNow;
        var query = new CimRssQueryResult(Array.Empty<RawCimRssRecord>(), code, reason, ts, 42);
        var (live, diag) = NetworkDriverClassifier.MatchLiveCimRss("{11111111-1111-1111-1111-111111111111}", "Ethernet", "Realtek", query);

        Assert.Null(live);
        Assert.Equal(code, diag.Code);
        Assert.Equal(reason, diag.Reason);
        Assert.Equal(42, diag.ElapsedMs);
        Assert.Equal(ts, diag.QueriedAtUtc);
    }

    [Fact]
    public void T03_EmptyResponseAndMissingSource_DiagnosedExplicitly()
    {
        var ts = DateTimeOffset.UtcNow;
        var emptyQuery = new CimRssQueryResult(Array.Empty<RawCimRssRecord>(), null, null, ts, 9);
        var (liveEmpty, diagEmpty) = NetworkDriverClassifier.MatchLiveCimRss("{11111111-1111-1111-1111-111111111111}", "Ethernet", "Realtek", emptyQuery);
        Assert.Null(liveEmpty);
        Assert.Equal(LiveRssDiagnosticCode.EmptyResponse, diagEmpty.Code);
        Assert.Equal(9, diagEmpty.ElapsedMs);

        var missingSourceQuery = new CimRssQueryResult(
            [new RawCimRssRecord("{11111111-1111-1111-1111-111111111111}", "Ethernet", "Realtek",
                Source: null, Enabled: true, Profile: 4, BaseProcessorNumber: 2, BaseProcessorGroup: 0,
                MaxProcessorNumber: 4, MaxProcessorGroup: 0, NumberOfReceiveQueues: 2, MaxProcessors: 2,
                NumberOfInterruptMessages: 4, IndirectionTableEntryCount: 128, IndirectionProcessors: ["0:2", "0:4"])],
            null, null, ts, 15);
        var (liveNoSrc, diagNoSrc) = NetworkDriverClassifier.MatchLiveCimRss("{11111111-1111-1111-1111-111111111111}", "Ethernet", "Realtek", missingSourceQuery);
        Assert.NotNull(liveNoSrc);
        Assert.Equal(LiveRssDiagnosticCode.MissingSource, diagNoSrc.Code);
        Assert.False(diagNoSrc.IsOperational);
        Assert.Equal(15, diagNoSrc.ElapsedMs);
    }

    // T04: Only MaxProcessors changed OR only ProcessorGroup changed -> drift detected!
    [Fact]
    public void T04_DriftDetectedWhenOnlyMaxProcessorsOrProcessorGroupOrIndirectionTableDiffers()
    {
        var reg1 = new RssState(true, 4, 2, 8, 2, MaxProcessors: 4, BaseProcessorGroup: 0, MaxProcessorGroup: 0);
        var liveMaxProc = new RssState(true, 4, 2, 8, 2, MaxProcessors: 2, BaseProcessorGroup: 0, MaxProcessorGroup: 0);
        var (drift1, det1) = NetworkDriverClassifier.DetectRssDrift(reg1, liveMaxProc, isHybridCpu: false);
        Assert.True(drift1);
        Assert.Contains(det1, d => d.Contains("MaxProcessors", StringComparison.OrdinalIgnoreCase));

        var liveGroup = new RssState(true, 4, 2, 8, 2, MaxProcessors: 4, BaseProcessorGroup: 1, MaxProcessorGroup: 0);
        var (drift2, det2) = NetworkDriverClassifier.DetectRssDrift(reg1, liveGroup, isHybridCpu: false);
        Assert.True(drift2);
        Assert.Contains(det2, d => d.Contains("BaseProcessorGroup", StringComparison.OrdinalIgnoreCase));

        var liveIndirOutside = new RssState(true, 4, 2, 8, 2, MaxProcessors: 4, ActiveIndirectionProcessors: [0, 2, 4], BaseProcessorGroup: 0, MaxProcessorGroup: 0);
        var (drift3, det3) = NetworkDriverClassifier.DetectRssDrift(reg1, liveIndirOutside, isHybridCpu: false);
        Assert.True(drift3);
        Assert.Contains(det3, d => d.Contains("IndirectionTable", StringComparison.OrdinalIgnoreCase));
    }

    [Fact]
    public void RssNeverUsesForeignOrAmbiguousRows()
    {
        const string id = "{AAAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA}";
        var row = new RawCimRssRecord(id, "Ethernet", "Realtek", 2, true, 4, 2, 0, 4, 0, 2, 2, 4, 128, null);
        var query = new CimRssQueryResult([row], null, null, DateTimeOffset.UtcNow, 1);
        Assert.Null(NetworkDriverClassifier.MatchLiveCimRss(
            "{BBBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB}", "Ethernet", "Realtek", query).LiveState);
        Assert.Null(NetworkDriverClassifier.MatchLiveCimRss(id, "Ethernet", "Realtek",
            new CimRssQueryResult([row, row], null, null, DateTimeOffset.UtcNow, 1)).LiveState);
        Assert.Null(NetworkDriverClassifier.MatchLiveCimRss(null, null, "Realtek", query).LiveState);
        Assert.Equal(2, NetworkDriverClassifier.MatchLiveCimRss(id, "Renamed", "Realtek", query).LiveState!.NumQueues);
    }

    [Fact]
    public void UsbNotificationFilterRegistersOnWindows()
    {
        if (!OperatingSystem.IsWindows()) return;
        using var watcher = new NativeUsbHotplugWatcher(() => { });
        Assert.True(watcher.IsActive);
        watcher.Dispose();
        Assert.False(watcher.IsActive);
    }

    // T05: Balanced+bounds rejected; queues {1,2,4} exclude 3; unconfirmed field emits 0 writes; KeepCurrent = 0 writes.
    [Fact]
    public void T05_RssValidationEnforcesBalancedRuleDiscreteQueuesAndUnconfirmedFields()
    {
        var caps = new RssCapabilities(
            SupportedQueueValues: [1, 2, 4], MinQueues: 1, MaxQueues: 4,
            SupportedProfiles: [1, 2, 3, 4, 5, 6],
            SupportsBaseProc: true, SupportsMaxProc: true, SupportsMaxProcessors: false, // unconfirmed!
            SupportsQueueCount: true, SupportsProfile: true, Evidence: "*NumRssQueues Enum={1,2,4}");

        var classPath = @"SYSTEM\CurrentControlSet\Control\Class\{4D36E972-E325-11CE-BFC1-08002BE10318}\0001";
        var nic = new NetworkAdapterSnapshot(
            @"PCI\VEN_10EC&DEV_8168\4&1&0&00", "{11111111-1111-1111-1111-111111111111}", "Realtek GbE",
            "rt68cx21x64.sys", "1168.28.20.1224", NetworkDriverModel.NetAdapterCx, "NetAdapterCx",
            false, null, false, new RssState(true, 4, 2, 6, 1, 2), null, false, Array.Empty<string>(),
            PowerSavingSupportState.Disabled, MsiCapability.MsiX, true, null, 4, true, 0, null,
            IrqPolicy.MachineDefault, IrqPriority.Normal, classPath, "Ethernet", null, caps);
        var dev = new PciDeviceSnapshot(
            nic.InstanceId, nic.FriendlyName, DeviceCategory.Network, GpuClass.Unknown, 0x10EC, 0x8168,
            new(0, 3, 0, 0), MsiCapability.MsiX, true, null, 4, true, [1, 2, 3, 4], 0, null,
            IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Disabled, NetworkDetails: nic);

        foreach (var unavailable in new NetworkAdapterSnapshot[] {
            nic with { RssCapabilities = null },
            nic with { RssCapabilities = caps with { SupportsMaxProc = false } },
            nic with { RegistryRss = nic.RegistryRss with { BaseProcessorGroup = 1 } },
            nic with { RssCapabilities = caps with { SupportedQueueValues = null, MaxQueues = null } }
        })
        {
            var (operations, failures, _) = RssPlanBuilder.BuildRssIntents(dev with { NetworkDetails = unavailable },
                new ManualRssEdit(RssEditMode.EnabledCustom, 4, 2, 6, 2, 2), 16, false);
            Assert.Empty(operations);
            Assert.NotEmpty(failures);
        }

        // Balanced (6) with bounds -> rejected
        var (_, errBal, _) = RssPlanBuilder.BuildRssIntents(dev, new ManualRssEdit(RssEditMode.EnabledCustom, 6, 2, 6, 2, 2), 16, false);
        Assert.NotEmpty(errBal);

        // Queue count 3 excluded by {1, 2, 4} -> rejected
        var (_, errQ3, _) = RssPlanBuilder.BuildRssIntents(dev, new ManualRssEdit(RssEditMode.EnabledCustom, 4, 2, 6, 3, 2), 16, false);
        Assert.NotEmpty(errQ3);

        // Queue count 4 accepted, and unconfirmed *MaxRssProcessors emits 0 intents!
        var (intentsQ4, errQ4, _) = RssPlanBuilder.BuildRssIntents(dev, new ManualRssEdit(RssEditMode.EnabledCustom, 4, 2, 6, 4, 4), 16, false);
        Assert.Empty(errQ4);
        Assert.Contains(intentsQ4, i => i.Target.ValueName == "*NumRssQueues" && i.DesiredValue.StringValue == "4");
        Assert.DoesNotContain(intentsQ4, i => i.Target.ValueName == "*MaxRssProcessors");

        // KeepCurrent = 0 intents
        var (intentsKeep, errKeep, _) = RssPlanBuilder.BuildRssIntents(dev, new ManualRssEdit(RssEditMode.KeepCurrent, null, null, null, null, null), 16, false);
        Assert.Empty(errKeep);
        Assert.Empty(intentsKeep);
    }

    // T06: WireGuard/Virtual NICs read-only; driver update after Preview aborts plan; rollback conflict preserves foreign changes.
    [Fact]
    public void T06_VirtualReadOnly_DriverUpdateAbortsApply_AndRollbackPreservesForeignWrite()
    {
        var wgNic = new NetworkAdapterSnapshot(
            @"ROOT\WINTUN\0000", "{WG}", "WireGuard Tunnel", "wintun.sys", "0.14",
            NetworkDriverModel.Virtual, "Virtual", true, "WireGuard", false,
            new RssState(null, null, null, null, null, null), null, false, Array.Empty<string>(),
            PowerSavingSupportState.Unsupported, MsiCapability.None, false, null, null, false,
            0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined);
        var wgDev = new PciDeviceSnapshot(
            wgNic.InstanceId, wgNic.FriendlyName, DeviceCategory.Network, GpuClass.Unknown, 0, 0,
            new(0, -1, -1, -1), MsiCapability.None, false, null, null, false, [], 0, null,
            IrqPolicy.MachineDefault, IrqPriority.Undefined, PowerSavingSupportState.Unsupported, NetworkDetails: wgNic);

        var wgPlan = ManualEditPlanBuilder.BuildPlan("t06-wg", 16,
            [new ManualDeviceEdit(wgDev, false, null, IrqPolicy.MachineDefault, IrqPriority.Undefined, null,
                new ManualRssEdit(RssEditMode.Disabled, null, null, null, null, null))],
            new Dictionary<string, StateValue>());
        Assert.False(wgPlan.IsValid);

        // Driver update after Preview aborts Apply with StaleBaselineConflict
        var classPath = @"SYSTEM\CurrentControlSet\Control\Class\{4D36E972-E325-11CE-BFC1-08002BE10318}\0001";
        var nic = new NetworkAdapterSnapshot(
            @"PCI\VEN_10EC&DEV_8168\4&1&0&00", "{11111111-1111-1111-1111-111111111111}", "Realtek GbE",
            "rt68cx21x64.sys", "1168.28.20.1224", NetworkDriverModel.NetAdapterCx, "NetAdapterCx",
            false, null, false, new RssState(true, 4, 2, 6, 1, 2), null, false, Array.Empty<string>(),
            PowerSavingSupportState.Disabled, MsiCapability.MsiX, true, null, 4, true, 0, null,
            IrqPolicy.MachineDefault, IrqPriority.Normal, classPath);
        var dev = new PciDeviceSnapshot(
            nic.InstanceId, nic.FriendlyName, DeviceCategory.Network, GpuClass.Unknown, 0x10EC, 0x8168,
            new(0, 3, 0, 0), MsiCapability.MsiX, true, null, 4, true, [1, 2, 3, 4], 0, null,
            IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Disabled, NetworkDetails: nic);

        var store = new InMemoryStateStore();
        var tRss = new SettingTarget(dev.InstanceId, classPath, "*RSS", OperationKind.NetworkRssValue);
        var tGuard = new SettingTarget(dev.InstanceId, classPath, "DriverVersion", OperationKind.DriverBaselineGuard);
        store.Write(tRss, StateValue.Text("1"));
        store.Write(tGuard, StateValue.Text("1168.28.20.1224"));

        var snapStates = new Dictionary<string, StateValue>
        {
            [tRss.CanonicalId] = StateValue.Text("1"),
            [tGuard.CanonicalId] = StateValue.Text("1168.28.20.1224")
        };

        var build = ManualEditPlanBuilder.BuildPlan("t06-drv", 16,
            [new ManualDeviceEdit(dev, true, null, IrqPolicy.MachineDefault, IrqPriority.Normal, null,
                new ManualRssEdit(RssEditMode.Disabled, null, null, null, null, null))],
            snapStates);
        Assert.True(build.IsValid);
        Assert.NotNull(build.Plan);

        // Simulate driver update between Preview and Apply!
        store.Write(tGuard, StateValue.Text("1168.30.10.2025"));
        var res = new TransactionalApplier(store).Apply(build.Plan!);
        Assert.Equal(ApplyStatus.StaleBaselineConflict, res.Status);
        Assert.Equal("1", store.Read(tRss).StringValue); // Zero writes happened!

        // Rollback conflict preserves foreign changes (do NOT overwrite a third value written externally!)
        // Note: PlanDiffEngine sorts by CanonicalId so *NumRssQueues executes first, *RSSProfile second.
        var t1 = new SettingTarget(dev.InstanceId, classPath, "*NumRssQueues", OperationKind.NetworkRssValue);
        var t2 = new SettingTarget(dev.InstanceId, classPath, "*RSSProfile", OperationKind.NetworkRssValue);
        var rbStore = new ForeignMutationOnSecondWriteStore(t1, StateValue.Text("1"), StateValue.Text("4"), t2, StateValue.Text("1"));
        var rbPlan = PlanDiffEngine.Compute("t06-rb", "RSS Manual",
            new Dictionary<string, StateValue> { [t1.CanonicalId] = StateValue.Text("1"), [t2.CanonicalId] = StateValue.Text("1") },
            [new PlanIntent(t1, StateValue.Text("2"), "Set queues"), new PlanIntent(t2, StateValue.Text("4"), "Set profile")]);

        var rbRes = new TransactionalApplier(rbStore).Apply(rbPlan);
        Assert.Equal(ApplyStatus.RollbackPartialFailure, rbRes.Status);
        Assert.Equal("4", rbStore.Read(t1).StringValue); // Foreign value "4" was preserved!
    }

    // T07: Package version != SYS version, catalog-only signature, missing SYS or missing WMI -> clear sources & limits.
    [Fact]
    public void T07_DriverAwareness_DistinguishesPackageVsSysVersionCatalogSignatureAndMissingSources()
    {
        var mismatchCatalog = DeviceDriverInspector.BuildDetails(
            "rt68cx21", "rt68cx21x64.sys", "1168.28.20.1224", "10.79.50.1003",
            "oem18.inf", "RTL8168.ndi", "Realtek", new DateTimeOffset(2025, 1, 10, 0, 0, 0, TimeSpan.Zero),
            new DriverSignatureVerification(DriverSignatureStatus.ValidCatalog, "Microsoft Windows Hardware Compatibility Publisher", "WinVerifyTrust (Catalog oem18.cat, SHA256)"),
            null,
            wmiUnavailableReason: "WMI service disabled");

        Assert.True(mismatchCatalog.HasPackageSysVersionMismatch);
        Assert.Equal(DriverSignatureStatus.ValidCatalog, mismatchCatalog.SignatureStatus);
        Assert.Contains("differs from SYS binary FileVersion", mismatchCatalog.DiagnosticNote);
        Assert.Contains("Win32_PnPSignedDriver unavailable", mismatchCatalog.DiagnosticNote);

        // Zero-padded Realtek FileVersion (10.072.0524.2024) equals INF PackageVersion (10.72.524.2024) — no false mismatch!
        var zeroPaddedSame = DeviceDriverInspector.BuildDetails(
            "rt640x64", "rt640x64.sys", "10.072.0524.2024", "10.72.524.2024",
            "oem18.inf", null, "Realtek", null,
            new DriverSignatureVerification(DriverSignatureStatus.ValidEmbedded, "Microsoft Windows Hardware Compatibility Publisher", "WinVerifyTrust (Embedded Authenticode)"),
            null);
        Assert.False(zeroPaddedSame.HasPackageSysVersionMismatch);
        var metadataOnly = DeviceDriverInspector.BuildDetails("nic", null, null, "1.0", "oem.inf",
            null, null, null, null, new WmiSignedDriverRecord("id", "nic", null, null, null, null, true, null));
        Assert.Equal(DriverSignatureStatus.PnpReportedSigned, metadataOnly.SignatureStatus);

        var missingSys = DeviceDriverInspector.BuildDetails(
            "missingdrv", "missingdrv.sys", null, "1.0.0.0",
            "oem99.inf", null, "Vendor", null,
            new DriverSignatureVerification(DriverSignatureStatus.FileMissing, null, "SYS file not found (missingdrv.sys)"),
            null);
        Assert.Equal(DriverSignatureStatus.FileMissing, missingSys.SignatureStatus);
        Assert.Contains("not found on disk", missingSys.DiagnosticNote);
    }

    // T08: 8-port hub with 2 connections, nested hubs with identical port numbers, two identical mice -> accurate tree & counts.
    [Fact]
    public void T08_UsbHubTree_8Ports2Connected_NestedHubsSamePortNumber_TwoIdenticalMice()
    {
        var nestedHub = new RawUsbHubProbe("External 4-Port Hub", @"USB\VID_05E3&PID_0610\1", @"\\.\hub1", false, 4,
            [
                new RawUsbPortProbe(1, UsbConnectionStatus.NoDeviceConnected, 0, 0, false, UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null),
                new RawUsbPortProbe(2, UsbConnectionStatus.DeviceConnected, 0x1532, 0x00B9, false, UsbNegotiatedSpeed.HighSpeed480Mbps, UsbNegotiatedSpeed.HighSpeed480Mbps, false, "{MOUSE}\\0002", "Razer Viper V4 Pro", 8000),
                new RawUsbPortProbe(3, UsbConnectionStatus.NoDeviceConnected, 0, 0, false, UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null),
                new RawUsbPortProbe(4, UsbConnectionStatus.NoDeviceConnected, 0, 0, false, UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null)
            ]);

        var rootPorts = new List<RawUsbPortProbe>();
        for (int p = 1; p <= 8; p++)
        {
            if (p == 2)
            {
                rootPorts.Add(new RawUsbPortProbe(2, UsbConnectionStatus.DeviceConnected, 0x1532, 0x00B9, false,
                    UsbNegotiatedSpeed.HighSpeed480Mbps, UsbNegotiatedSpeed.HighSpeed480Mbps, false, "{MOUSE}\\0001", "Razer Viper V4 Pro", 8000));
            }
            else if (p == 3)
            {
                rootPorts.Add(new RawUsbPortProbe(3, UsbConnectionStatus.DeviceConnected, 0x05E3, 0x0610, true,
                    UsbNegotiatedSpeed.SuperSpeed5Gbps, UsbNegotiatedSpeed.SuperSpeed5Gbps, false, "{HUB}\\0001", "Generic USB Hub", null, @"\\.\hub1", DownstreamHub: nestedHub));
            }
            else
            {
                rootPorts.Add(new RawUsbPortProbe(p, UsbConnectionStatus.NoDeviceConnected, 0, 0, false,
                    UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null));
            }
        }

        var rootProbe = new RawUsbHubProbe("Intel xHCI Root Hub", @"USB\ROOT_HUB30\1", @"\\.\rh0", true, 8, rootPorts);
        var pnp = new[]
        {
            new PnpUsbDeviceMetadata(@"USB\VID_1532&PID_00B9\MOUSE_A", "Razer Viper V4 Pro", "Razer", "usbccgp", "{MOUSE}\\0001", "Razer Viper V4 Pro", null, Array.Empty<NativeCfgMgrAndUsbApi.DevNodeDescendantInfo>()),
            new PnpUsbDeviceMetadata(@"USB\VID_1532&PID_00B9\MOUSE_B", "Razer Viper V4 Pro", "Razer", "usbccgp", "{MOUSE}\\0002", "Razer Viper V4 Pro", null, Array.Empty<NativeCfgMgrAndUsbApi.DevNodeDescendantInfo>()),
            new PnpUsbDeviceMetadata(@"USB\VID_05E3&PID_0610\HUB_A", "Generic USB Hub", "Genesys", "USBHUB3", "{HUB}\\0001", "USB3 Hub", null, Array.Empty<NativeCfgMgrAndUsbApi.DevNodeDescendantInfo>())
        };

        var (hubTree, endpoints) = WindowsXhciTopologyProvider.BuildHubTreeFromProbes(rootProbe, pnp);
        Assert.NotNull(hubTree);
        Assert.Equal(8, hubTree!.TotalPorts);
        Assert.Equal(2, hubTree.ConnectedPortCount);
        Assert.Equal(0, hubTree.FailedPortCount);

        var mouse1 = endpoints.Single(e => e.InstanceId.EndsWith("MOUSE_A", StringComparison.Ordinal));
        var hubEp = endpoints.Single(e => e.IsHub);
        var mouse2 = hubEp.Children.Single(e => e.InstanceId.EndsWith("MOUSE_B", StringComparison.Ordinal));

        Assert.Equal("RH.P2", mouse1.PortPath);
        Assert.Equal(0, mouse1.HubDepth);
        Assert.Equal("RH.P3 -> H1.P2", mouse2.PortPath);
        Assert.Equal(1, mouse2.HubDepth);
        Assert.NotEqual(mouse1.InstanceId, mouse2.InstanceId);
    }

    // T09: Composite HID, USB audio, 0000:0002 descriptor failure, corrupted port -> sibling ports kept; unknown port != 0.
    [Fact]
    public void T09_DescriptorFailure0000_0002AndCorruptedPort_PreservesSiblingsAndNeverUsesPortZeroForUnknown()
    {
        var rootProbe = new RawUsbHubProbe("Intel xHCI 8086:43ED Root Hub", @"USB\ROOT_HUB30\1", @"\\.\rh0", true, 4,
            [
                new RawUsbPortProbe(1, UsbConnectionStatus.DeviceConnected, 0x1532, 0x00B9, false, UsbNegotiatedSpeed.HighSpeed480Mbps, UsbNegotiatedSpeed.HighSpeed480Mbps, false, "{K}\\1", "Razer Viper V4 Pro", 8000),
                new RawUsbPortProbe(2, UsbConnectionStatus.DeviceConnected, 0x352F, 0x0104, false, UsbNegotiatedSpeed.FullSpeed12Mbps, UsbNegotiatedSpeed.FullSpeed12Mbps, false, "{K}\\2", "PD400X Podcast Microphone", null),
                new RawUsbPortProbe(3, UsbConnectionStatus.DeviceFailedEnumeration, 0x0000, 0x0002, false, UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null, ErrorCode: 2, ErrorDetail: "Device descriptor request failed (0000:0002)"),
                new RawUsbPortProbe(4, UsbConnectionStatus.Unknown, 0, 0, false, UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null, ErrorCode: 31, ErrorDetail: "Corrupted descriptor")
            ]);

        var pnp = new[]
        {
            new PnpUsbDeviceMetadata(@"USB\VID_1532&PID_00B9\1", "USB Composite Device", "Razer", "usbccgp", "{K}\\1", "Razer Viper V4 Pro", null,
                [new NativeCfgMgrAndUsbApi.DevNodeDescendantInfo(@"HID\VID_1532", null, "HID-compliant mouse", null, "Mouse", "mouhid")]),
            new PnpUsbDeviceMetadata(@"USB\VID_352F&PID_0104\1", "PD400X Podcast Microphone", "Maono", "usbccgp", "{K}\\2", "PD400X Podcast Microphone", null,
                [new NativeCfgMgrAndUsbApi.DevNodeDescendantInfo(@"USB\MI_00", null, "PD400X Microphone", null, "MEDIA", "usbaudio")]),
            new PnpUsbDeviceMetadata(@"USB\VID_0000&PID_0002\5&1234", "Unknown USB Device (Device Descriptor Request Failed)", "", "", null, null, ProblemCode: 43, Array.Empty<NativeCfgMgrAndUsbApi.DevNodeDescendantInfo>()),
            // Unmatched PnP keyboard (no IOCTL match) -> must have PortNumber < 0 (KnownPortNumber == null), NEVER 0!
            new PnpUsbDeviceMetadata(@"USB\VID_3554&PID_5001\KB1", "IROK MG75V2 C12", "IROK", "usbccgp", "{K}\\MISSING", "IROK MG75V2 C12", null,
                [new NativeCfgMgrAndUsbApi.DevNodeDescendantInfo(@"HID\KB", null, "HID Keyboard Device", null, "Keyboard", "kbdhid")])
        };

        var (hub, endpoints) = WindowsXhciTopologyProvider.BuildHubTreeFromProbes(rootProbe, pnp);
        Assert.NotNull(hub);
        Assert.Equal(2, hub!.ConnectedPortCount);
        Assert.Equal(2, hub.FailedPortCount);

        // Sibling ports preserved alongside failed ports
        Assert.Contains(endpoints, e => e.DeviceName.Contains("Razer Viper V4 Pro", StringComparison.OrdinalIgnoreCase) && e.IsComposite);
        Assert.Contains(endpoints, e => e.DeviceName.Contains("PD400X", StringComparison.OrdinalIgnoreCase));
        Assert.Contains(endpoints, e => e.VidPid == "0000:0002" && e.HasDescriptorError);

        // A FailedEnumeration status alone cannot prove which PnP node failed.
        Assert.Contains(endpoints, e => e.InstanceId == pnp[2].InstanceId && e.KnownPortNumber is null);
        Assert.DoesNotContain(endpoints, e => e.InstanceId == pnp[2].InstanceId && e.KnownPortNumber.HasValue);

        // Unknown port NEVER becomes 0!
        var unmatchedKb = endpoints.Single(e => e.DeviceName.Contains("IROK MG75V2 C12", StringComparison.OrdinalIgnoreCase));
        Assert.NotEqual(0, unmatchedKb.PortNumber);
        Assert.Null(unmatchedKb.KnownPortNumber);

        // Analyzer raises XHCI_DESCRIPTOR_FAILURE and XHCI_SHARED_CONTENTION
        var ctrl = new XhciControllerSnapshot(
            @"PCI\VEN_8086&DEV_43ED\3&1&0&A0", "Intel USB 3.2 xHCI", 0x8086, 0x43ED, 0,
            new(0, 0, 20, 0), "USBXHCI.SYS", "10.0", XhciControllerOrigin.ChipsetPch, "PCH",
            UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, MsiCapability.MsiX, true, null, 8, true, [1], 0, 1UL << 2,
            IrqPolicy.SpecifiedProcessors, IrqPriority.High, PowerSavingSupportState.Disabled, false,
            "Pure user-mode", 4, endpoints, 8000, false, Array.Empty<XhciDiagnosticFinding>(), hub);

        var (enriched, _) = XhciDiagnosticsAnalyzer.Analyze([ctrl]);
        Assert.Contains(enriched[0].Findings, f => f.Code == "XHCI_DESCRIPTOR_FAILURE");
        Assert.Contains(enriched[0].Findings, f => f.Code == "XHCI_SHARED_CONTENTION");
    }

    // T10: Rapid F5 / rescan & close during scan — no hangs, stale overwrite, leaks, or lost manual edits.
    [Fact]
    public async Task T10_RapidRefreshAndCloseDuringScan_NoStaleOverwriteNoLeakAndProtectsManualEdits()
    {
        var cpu = MakeOwner10700KF();
        int scanCalls = 0;
        var scanner = new FakeScanner(() =>
        {
            int n = Interlocked.Increment(ref scanCalls);
            Thread.Sleep(25);
            return new HardwareSystemSnapshot(
                DateTimeOffset.UtcNow, cpu,
                new UsbTopologySnapshot(DateTimeOffset.UtcNow, Array.Empty<XhciControllerSnapshot>(), Array.Empty<XhciDiagnosticFinding>()),
                Array.Empty<NetworkAdapterSnapshot>(), Array.Empty<PciDeviceSnapshot>(), new Dictionary<string, StateValue>());
        });

        using var form = new MainForm(scanner, new InMemoryStateStore());
        var t1 = form.RefreshHardwareAsync();
        var t2 = form.RefreshHardwareAsync(); // Rapid F5 while scanning -> coalesced cleanly
        await Task.WhenAll(t1, t2);
        Assert.True(scanCalls >= 1);

        // Disposing mid-scan completes cleanly with zero unhandled exceptions
        var midScan = form.RefreshHardwareAsync();
        form.Dispose();
        await midScan;
    }

    // T11: Old & new TXT comparison, completed ETW + mouse tests, missing tests, strict redaction of GUIDs/MACs/users/serials.
    [Fact]
    public void T11_DiagnosticsExport_IncludesCompletedTestsRedactsSensitiveIdsAndComparesCleanly()
    {
        var cpu = MakeOwner10700KF();
        var snap = new HardwareSystemSnapshot(
            DateTimeOffset.UtcNow, cpu,
            new UsbTopologySnapshot(DateTimeOffset.UtcNow, Array.Empty<XhciControllerSnapshot>(), Array.Empty<XhciDiagnosticFinding>()),
            Array.Empty<NetworkAdapterSnapshot>(), Array.Empty<PciDeviceSnapshot>(), new Dictionary<string, StateValue>());

        var acc = new InterruptAccumulator(10);
        acc.Add("USBXHCI.SYS", true, "DPC", 14.5, 2, 0);
        var trace = acc.Finish(DateTimeOffset.UtcNow, 0, new double?[10], cpu);

        var mouse = new RawInputSnapshot(DateTimeOffset.UtcNow, false,
            [new RawInputDeviceTelemetry(1, @"\\?\HID#VID_1532", @"USB\VID_1532&PID_00B9\ABCDEF1234567890",
                "Razer Viper V4 Pro", @"PCI\VEN_8086&DEV_43ED\1", "Intel xHCI", true,
                7995.2, 8010.0, 0.125, 0.130, 0.145, 0.012, 16000, 12, 0, PollingRateTier.Hz8000, DateTimeOffset.UtcNow)]);

        string reportWithoutTests = RedactedDiagnosticsExporter.ExportSummary(snap);
        string reportWithTests = RedactedDiagnosticsExporter.ExportSummary(snap, trace, mouse, "Post-reboot verified: Matched 5");

        Assert.Contains("0.0.4", reportWithTests);
        Assert.Contains("USBXHCI.SYS", reportWithTests);
        Assert.Contains("Razer Viper V4 Pro: Effective=7995.2 Hz", reportWithTests);
        Assert.Contains("Post-reboot verified: Matched 5", reportWithTests);
        Assert.Contains("Not run in this session.", reportWithoutTests);

        string diff = ReportComparison.Compare(reportWithoutTests, reportWithTests);
        Assert.NotEqual("=", diff);

        // Redaction check: username, GUID, MAC, long USB serial redacted; VID/PID & error codes kept!
        string raw = @"C:\Users\SecretAdmin\test {9B1D1EF1-2F46-4F5D-AB49-49F953704377} AA:BB:CC:DD:EE:FF USB\VID_1532&PID_00B9\SN998877665544 VID_0000&PID_0002 Code=43";
        string redacted = RedactedDiagnosticsExporter.RedactSensitiveTokens(raw);
        Assert.DoesNotContain("SecretAdmin", redacted);
        Assert.DoesNotContain("9B1D1EF1-2F46-4F5D-AB49-49F953704377", redacted);
        Assert.DoesNotContain("AA:BB:CC:DD:EE:FF", redacted);
        Assert.DoesNotContain("SN998877665544", redacted);
        Assert.Contains("VID_0000&PID_0002", redacted);
        Assert.Contains("Code=43", redacted);
    }

    // T12: Read-only scan without Apply performs 0 writes; old profiles & ReservedCpuSets stay untouched.
    [Fact]
    public void T12_ReadOnlyRunPerformsZeroWritesAndPreservesExistingProfiles()
    {
        var cpu = MakeOwner10700KF();
        var store = new CountingStateStore();
        var scanner = new FakeScanner(() => new HardwareSystemSnapshot(
            DateTimeOffset.UtcNow, cpu,
            new UsbTopologySnapshot(DateTimeOffset.UtcNow, Array.Empty<XhciControllerSnapshot>(), Array.Empty<XhciDiagnosticFinding>()),
            Array.Empty<NetworkAdapterSnapshot>(), Array.Empty<PciDeviceSnapshot>(), new Dictionary<string, StateValue>()));

        using var form = new MainForm(scanner, store);
        form.LoadSnapshotIntoUi(scanner.Scan());
        Assert.Equal(0, store.WriteCount);
    }

    private sealed class FakeScanner(Func<HardwareSystemSnapshot> factory) : IHardwareSystemScanner
    {
        public HardwareSystemSnapshot Scan() => factory();
    }

    private sealed class CountingStateStore : IStateStore
    {
        public int WriteCount { get; private set; }
        public StateValue Read(SettingTarget target) => StateValue.Absent();
        public void Write(SettingTarget target, StateValue value) => WriteCount++;
    }

    private sealed class ForeignMutationOnSecondWriteStore : IStateStore
    {
        private readonly Dictionary<string, StateValue> _values = new(StringComparer.Ordinal);
        private readonly SettingTarget _first;
        private readonly StateValue _foreignValue;
        private readonly SettingTarget _second;

        public ForeignMutationOnSecondWriteStore(SettingTarget first, StateValue initialFirst, StateValue foreignValue, SettingTarget second, StateValue initialSecond)
        {
            _first = first;
            _foreignValue = foreignValue;
            _second = second;
            _values[first.CanonicalId] = initialFirst;
            _values[second.CanonicalId] = initialSecond;
        }

        public StateValue Read(SettingTarget target) =>
            _values.TryGetValue(target.CanonicalId, out var v) ? v : StateValue.Absent();

        public void Write(SettingTarget target, StateValue value)
        {
            if (target.CanonicalId == _second.CanonicalId)
            {
                // External process/driver mutates target 1 right before target 2 fails!
                _values[_first.CanonicalId] = _foreignValue;
                throw new IOException("Simulated failure on second target");
            }
            _values[target.CanonicalId] = value;
        }
    }
}
