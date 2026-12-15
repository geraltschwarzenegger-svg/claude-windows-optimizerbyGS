using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Optimization;
using Xunit;

namespace Exovance.Tests;

public sealed class AutoOptimizationAuditTests
{
    private static PciDeviceSnapshot Dev(
        DeviceCategory category,
        int id,
        string? name = null,
        GpuClass gpuClass = GpuClass.Unknown,
        XhciControllerOrigin xhciOrigin = XhciControllerOrigin.ChipsetPch,
        int usbEndpoints = 0,
        bool hasHighRateMouse = false,
        int[]? liveVectors = null,
        NetworkDriverModel netModel = NetworkDriverModel.NetAdapterCx)
    {
        ushort devId = (ushort)(id & 0xFFFF);
        XhciControllerSnapshot? xhci = category == DeviceCategory.UsbXhci
            ? new XhciControllerSnapshot(
                $@"PCI\VEN_8086&DEV_{devId:X4}\3&1&0&{devId:X2}",
                name ?? $"USB xHCI #{id}",
                0x8086, devId, 0, new(0, 0, 20, id & 7), "USBXHCI.SYS", "10.0",
                xhciOrigin, xhciOrigin.ToString(), UsbNegotiatedSpeed.SuperSpeedPlus10Gbps,
                MsiCapability.MsiX, true, null, 8, true, liveVectors ?? [1], 0, null,
                IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Disabled, false,
                "Pure user-mode", 8,
                Enumerable.Range(0, usbEndpoints).Select(e =>
                    new UsbEndpointNode(
                        PortNumber: e + 1,
                        HubDepth: 0,
                        DeviceName: e == 0 && hasHighRateMouse ? "Razer Viper V4 Pro" : $"USB Dev {e}",
                        Manufacturer: e == 0 && hasHighRateMouse ? "Razer" : "Generic",
                        VendorId: e == 0 && hasHighRateMouse ? (ushort)0x1532 : (ushort)0x1234,
                        ProductId: (ushort)(0x0010 + e),
                        InstanceId: $@"USB\VID_1532&PID_{e:X4}\1",
                        Role: e == 0 && hasHighRateMouse ? UsbDeviceRole.Mouse : UsbDeviceRole.Keyboard,
                        NegotiatedSpeed: UsbNegotiatedSpeed.HighSpeed480Mbps,
                        MaxSupportedSpeed: UsbNegotiatedSpeed.HighSpeed480Mbps,
                        IsSpeedDowngraded: false,
                        IsHub: false,
                        IsComposite: false,
                        LivePollingHz: e == 0 && hasHighRateMouse ? 8000.0 : null,
                        PowerSavingState: PowerSavingSupportState.Disabled,
                        Children: Array.Empty<UsbEndpointNode>())).ToArray(),
                hasHighRateMouse ? 8000 : null, usbEndpoints == 0, Array.Empty<XhciDiagnosticFinding>())
            : null;

        NetworkAdapterSnapshot? nic = category == DeviceCategory.Network
            ? new NetworkAdapterSnapshot(
                InstanceId: $@"PCI\VEN_10EC&DEV_{devId:X4}\4&1&0&{devId:X2}",
                InterfaceGuid: $"net-{id}",
                FriendlyName: name ?? $"Realtek PCIe GbE #{id}",
                DriverFileName: "rt640x64.sys",
                DriverVersion: "11.20",
                DriverModel: netModel,
                DriverModelEvidence: "NetAdapterCx",
                IsVirtual: netModel == NetworkDriverModel.Virtual,
                VirtualReason: null,
                IsModdedDriverLikely: false,
                RegistryRss: new RssState(true, 1, 2, 14, 4, 4),
                LiveCimRss: null,
                HasRssDrift: false,
                RssDriftDetails: Array.Empty<string>(),
                PowerSavingState: PowerSavingSupportState.Disabled,
                MsiCapability: MsiCapability.MsiX,
                MsiEnabled: true,
                MsiLimit: null,
                MsiMaxSupported: 8,
                SupportsIntx: true,
                AffinityGroup: 0,
                AffinityMask: null,
                IrqPolicy: IrqPolicy.MachineDefault,
                IrqPriority: IrqPriority.Normal)
            : null;

        return new PciDeviceSnapshot(
            $@"PCI\VEN_10DE&DEV_{devId:X4}\4&1&0&{devId:X2}",
            name ?? $"{category} #{id}",
            category,
            category == DeviceCategory.Gpu ? (gpuClass == GpuClass.Unknown ? GpuClass.Discrete : gpuClass) : GpuClass.Unknown,
            category == DeviceCategory.Gpu ? (ushort)0x10DE : (ushort)0x8086,
            devId,
            new PciLocationInfo(0, category == DeviceCategory.Gpu ? 1 : 0, id & 31, 0),
            MsiCapability.MsiX,
            true, null, 32, true,
            liveVectors ?? [1],
            0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unknown,
            XhciDetails: xhci, NetworkDetails: nic);
    }

    private static CpuTopologySnapshot UniformCpu(CpuVendor vendor, string name, int cores, bool smt, int ccdCount = 1, bool singleCcdVCache = false, bool dualCcdVCacheOnCcd0 = false)
    {
        int tpc = smt ? 2 : 1;
        int coresPerCcd = Math.Max(1, cores / ccdCount);
        var raw = new List<RawLogicalCpuDescriptor>();
        int globalIdx = 0;
        for (int core = 0; core < cores; core++)
        {
            int ccd = Math.Min(ccdCount - 1, core / coresPerCcd);
            long l3 = vendor == CpuVendor.Amd && ((singleCcdVCache && ccdCount == 1) || (dualCcdVCacheOnCcd0 && ccd == 0))
                ? 96L * 1024 * 1024
                : 32L * 1024 * 1024;
            for (int t = 0; t < tpc; t++)
            {
                raw.Add(new RawLogicalCpuDescriptor(0, globalIdx++, core, 0, ccd, l3, 0));
            }
        }
        return CpuTopologyBuilder.Build(vendor, name, raw, null, "Synthetic");
    }

    private static CpuTopologySnapshot IntelHybridCpu(string name, int pCores, int eCores, int lpECores = 0, bool pSmt = true)
    {
        var raw = new List<RawLogicalCpuDescriptor>();
        int g = 0;
        int phys = 0;
        byte pEff = lpECores > 0 ? (byte)2 : (byte)1;
        byte eEff = lpECores > 0 ? (byte)1 : (byte)0;

        for (int p = 0; p < pCores; p++, phys++)
        {
            raw.Add(new RawLogicalCpuDescriptor(0, g++, phys, pEff, 0, 24L * 1024 * 1024, 0));
            if (pSmt)
            {
                raw.Add(new RawLogicalCpuDescriptor(0, g++, phys, pEff, 0, 24L * 1024 * 1024, 0));
            }
        }
        for (int e = 0; e < eCores; e++, phys++)
        {
            raw.Add(new RawLogicalCpuDescriptor(0, g++, phys, eEff, 0, 24L * 1024 * 1024, 0));
        }
        for (int l = 0; l < lpECores; l++, phys++)
        {
            raw.Add(new RawLogicalCpuDescriptor(0, g++, phys, 0, -1, 0, 0));
        }
        return CpuTopologyBuilder.Build(CpuVendor.Intel, name, raw, null, "Synthetic");
    }

    private static PciDeviceSnapshot[] OwnerHardwareDevices() =>
    [
        Dev(DeviceCategory.Gpu, 0x2882, "NVIDIA GeForce RTX 4060", GpuClass.Discrete, liveVectors: [1]),
        Dev(DeviceCategory.UsbXhci, 0x06ED, "Intel USB 3.2 xHCI", xhciOrigin: XhciControllerOrigin.ChipsetPch, usbEndpoints: 2, hasHighRateMouse: true),
        Dev(DeviceCategory.Network, 0x8168, "Realtek PCIe GbE Family Controller", netModel: NetworkDriverModel.NetAdapterCx),
        Dev(DeviceCategory.Audio, 0x06C8, "Intel HD Audio"),
        Dev(DeviceCategory.Audio, 0x22BE, "NVIDIA HD Audio")
    ];

    [Fact]
    public void OwnerConfig_Intel_i7_10700KF_8C16T_MatchesExactStandardRegressionLayout()
    {
        var cpu = UniformCpu(CpuVendor.Intel, "Intel Core i7-10700KF", cores: 8, smt: true);
        var devices = OwnerHardwareDevices();

        var plan = new UnifiedOptimizationPlanner().BuildPlan("owner-10700kf", OptimizationProfile.Standard, cpu, devices, new Dictionary<string, StateValue>());
        var map = CoreMapAnalyzer.BuildFromPlannedDecisions(cpu, plan);

        Assert.Equal(0, map.CollisionCoreCount);
        Assert.Equal(0, map.Core0DeviceCount);

        var usb = plan.Decisions.Single(d => d.Category == DeviceCategory.UsbXhci);
        var nic = plan.Decisions.Single(d => d.Category == DeviceCategory.Network);
        var audios = plan.Decisions.Where(d => d.Category == DeviceCategory.Audio).ToArray();
        var gpu = plan.Decisions.Single(d => d.Category == DeviceCategory.Gpu);

        Assert.Equal([2], usb.AssignedLogicalCpus);
        Assert.Equal(IrqPriority.High, usb.Priority);
        Assert.Equal([4], nic.AssignedLogicalCpus);
        Assert.Equal(IrqPriority.Normal, nic.Priority);
        Assert.Equal([6], audios[0].AssignedLogicalCpus);
        Assert.Equal([8], audios[1].AssignedLogicalCpus);
        Assert.Equal([12, 14], gpu.AssignedLogicalCpus);
        Assert.Equal(IrqPriority.Normal, gpu.Priority);

        Assert.DoesNotContain(plan.Decisions.SelectMany(d => d.AssignedLogicalCpus), c => c == 0);
    }

    [Fact]
    public void Intel_4C8T_ZeroCollisionBetweenGpuUsbAndNetwork()
    {
        var cpu = UniformCpu(CpuVendor.Intel, "Intel Core i3 4C/8T", cores: 4, smt: true);
        var devices = new[]
        {
            Dev(DeviceCategory.Gpu, 1, "RTX 4060"),
            Dev(DeviceCategory.UsbXhci, 2, "Mouse xHCI", hasHighRateMouse: true, usbEndpoints: 2),
            Dev(DeviceCategory.Network, 3, "Realtek GbE"),
            Dev(DeviceCategory.Audio, 4, "HD Audio")
        };

        var plan = new UnifiedOptimizationPlanner().BuildPlan("4c8t", OptimizationProfile.Standard, cpu, devices, new Dictionary<string, StateValue>());
        var usb = plan.Decisions.Single(d => d.Category == DeviceCategory.UsbXhci);
        var gpu = plan.Decisions.Single(d => d.Category == DeviceCategory.Gpu);
        var nic = plan.Decisions.Single(d => d.Category == DeviceCategory.Network);

        Assert.Empty(usb.AssignedLogicalCpus.Intersect(gpu.AssignedLogicalCpus));
        Assert.Empty(usb.AssignedLogicalCpus.Intersect(nic.AssignedLogicalCpus));
        Assert.Empty(gpu.AssignedLogicalCpus.Intersect(nic.AssignedLogicalCpus));
        Assert.DoesNotContain(0, usb.AssignedLogicalCpus);
        Assert.DoesNotContain(0, gpu.AssignedLogicalCpus);
    }

    [Fact]
    public void Intel_6C12T_IsolatesAllFiveDevicesWithZeroCollisions()
    {
        var cpu = UniformCpu(CpuVendor.Intel, "Intel Core i5 6C/12T", cores: 6, smt: true);
        var plan = new UnifiedOptimizationPlanner().BuildPlan("6c12t", OptimizationProfile.Standard, cpu, OwnerHardwareDevices(), new Dictionary<string, StateValue>());
        var map = CoreMapAnalyzer.BuildFromPlannedDecisions(cpu, plan);

        Assert.Equal(0, map.CollisionCoreCount);
        Assert.Equal(0, map.Core0DeviceCount);
    }

    [Fact]
    public void Intel_Hybrid_2P8E_NeverSplitsGpuAcrossPAndECores_AndArrowLakeAvoidsLpE()
    {
        var cpu2P8E = IntelHybridCpu("Intel Core i5-1235U 2P+8E", pCores: 2, eCores: 8);
        var plan1 = new UnifiedOptimizationPlanner().BuildPlan("2p8e", OptimizationProfile.Standard, cpu2P8E, OwnerHardwareDevices(), new Dictionary<string, StateValue>());
        var gpu1 = plan1.Decisions.Single(d => d.Category == DeviceCategory.Gpu);
        var gpuCoreTypes = gpu1.AssignedLogicalCpus
            .Select(i => cpu2P8E.LogicalCpus.Single(c => c.GlobalIndex == i).Tier)
            .Distinct()
            .ToArray();
        Assert.Single(gpuCoreTypes);

        var arrowLake = IntelHybridCpu("Intel Core Ultra 9 285H", pCores: 6, eCores: 8, lpECores: 2, pSmt: false);
        var plan2 = new UnifiedOptimizationPlanner().BuildPlan("arl", OptimizationProfile.Standard, arrowLake, OwnerHardwareDevices(), new Dictionary<string, StateValue>());
        var map2 = CoreMapAnalyzer.BuildFromPlannedDecisions(arrowLake, plan2);
        Assert.Equal(0, map2.CollisionCoreCount);
        Assert.DoesNotContain(
            plan2.Decisions.SelectMany(d => d.AssignedLogicalCpus),
            idx => arrowLake.LogicalCpus.Single(c => c.GlobalIndex == idx).Tier == CoreTier.EfficiencyLowPower);
    }

    [Theory]
    [InlineData("AMD Ryzen 5 5600X", 6, 1, false, false)]
    [InlineData("AMD Ryzen 7 7800X3D", 8, 1, true, false)]
    [InlineData("AMD Ryzen 7 9800X3D", 8, 1, true, false)]
    [InlineData("AMD Ryzen 9 7950X3D", 16, 2, false, true)]
    [InlineData("AMD Ryzen 9 9950X3D", 16, 2, false, true)]
    [InlineData("AMD EPYC / Threadripper 4-CCD 32C/64T", 32, 4, false, false)]
    public void AmdTopologies_5600X_7800X3D_9800X3D_7950X3D_9950X3D_MultiCcd_AllocateCleanly(
        string name, int cores, int ccdCount, bool singleVCache, bool dualVCache)
    {
        var cpu = UniformCpu(CpuVendor.Amd, name, cores, smt: true, ccdCount: ccdCount, singleCcdVCache: singleVCache, dualCcdVCacheOnCcd0: dualVCache);
        var devices = cores >= 8
            ? new[]
            {
                Dev(DeviceCategory.Gpu, 1, "RTX 4090"),
                Dev(DeviceCategory.UsbXhci, 2, "CPU USB xHCI", xhciOrigin: XhciControllerOrigin.CpuDirect, hasHighRateMouse: true, usbEndpoints: 2),
                Dev(DeviceCategory.UsbXhci, 3, "PCH USB xHCI", xhciOrigin: XhciControllerOrigin.ChipsetPch, usbEndpoints: 1),
                Dev(DeviceCategory.Network, 4, "Intel 2.5GbE"),
                Dev(DeviceCategory.Network, 5, "Realtek GbE"),
                Dev(DeviceCategory.Audio, 6, "Realtek Audio"),
                Dev(DeviceCategory.Audio, 7, "Display Audio")
            }
            : OwnerHardwareDevices();

        var plan = new UnifiedOptimizationPlanner().BuildPlan("amd", OptimizationProfile.Standard, cpu, devices, new Dictionary<string, StateValue>());
        var map = CoreMapAnalyzer.BuildFromPlannedDecisions(cpu, plan);
        Assert.Equal(0, map.CollisionCoreCount);
        Assert.Equal(0, map.Core0DeviceCount);

        if (dualVCache)
        {
            var vcacheCcds = cpu.CcdDomains.Where(d => d.IsVCache).Select(d => d.CcdIndex).ToHashSet();
            Assert.All(plan.Decisions.SelectMany(d => d.AssignedLogicalCpus), idx =>
                Assert.DoesNotContain(cpu.LogicalCpus.Single(c => c.GlobalIndex == idx).CcdIndex, vcacheCcds));
        }
    }

    [Fact]
    public void DisabledSmt_4C4T_And_8C8T_ZeroCollisionsAndSafeAllocation()
    {
        var cpu4C4T = UniformCpu(CpuVendor.Intel, "4C/4T No-SMT", cores: 4, smt: false);
        var devices4 = new[]
        {
            Dev(DeviceCategory.Gpu, 1, "GPU"),
            Dev(DeviceCategory.UsbXhci, 2, "USB Mouse", hasHighRateMouse: true, usbEndpoints: 1),
            Dev(DeviceCategory.Network, 3, "NIC")
        };
        var plan4 = new UnifiedOptimizationPlanner().BuildPlan("4c4t", OptimizationProfile.Standard, cpu4C4T, devices4, new Dictionary<string, StateValue>());
        var map4 = CoreMapAnalyzer.BuildFromPlannedDecisions(cpu4C4T, plan4);
        Assert.Equal(0, map4.CollisionCoreCount);
        Assert.Equal(0, map4.Core0DeviceCount);

        var cpu8C8T = UniformCpu(CpuVendor.Intel, "8C/8T No-SMT", cores: 8, smt: false);
        var plan8 = new UnifiedOptimizationPlanner().BuildPlan("8c8t", OptimizationProfile.Standard, cpu8C8T, OwnerHardwareDevices(), new Dictionary<string, StateValue>());
        var map8 = CoreMapAnalyzer.BuildFromPlannedDecisions(cpu8C8T, plan8);
        Assert.Equal(0, map8.CollisionCoreCount);
        Assert.Equal(0, map8.Core0DeviceCount);
    }

    [Fact]
    public void InsufficientCoresForIsolatedAssignment_SharesGracefullyWithoutCollidingMouse()
    {
        var cpu = UniformCpu(CpuVendor.Intel, "4C/4T Crowded", cores: 4, smt: false);
        var devices = new[]
        {
            Dev(DeviceCategory.Gpu, 1, "GPU"),
            Dev(DeviceCategory.UsbXhci, 2, "Mouse xHCI", hasHighRateMouse: true, usbEndpoints: 2),
            Dev(DeviceCategory.Network, 3, "NIC 1"),
            Dev(DeviceCategory.Network, 4, "NIC 2"),
            Dev(DeviceCategory.Audio, 5, "Audio 1"),
            Dev(DeviceCategory.Audio, 6, "Audio 2")
        };

        var plan = new UnifiedOptimizationPlanner().BuildPlan("crowded", OptimizationProfile.Standard, cpu, devices, new Dictionary<string, StateValue>());
        Assert.Equal(devices.Length, plan.Decisions.Count);

        var mouseCpu = plan.Decisions.Single(d => d.Category == DeviceCategory.UsbXhci).AssignedLogicalCpus.Single();
        var gpuCpus = plan.Decisions.Single(d => d.Category == DeviceCategory.Gpu).AssignedLogicalCpus;
        Assert.DoesNotContain(mouseCpu, gpuCpus);
        Assert.DoesNotContain(plan.Decisions.Where(d => d.Category != DeviceCategory.UsbXhci).SelectMany(d => d.AssignedLogicalCpus), c => c == mouseCpu);
    }

    [Fact]
    public void DualGpu_And_MultipleUsbControllers_PrioritizeCpuDirectAndAvoidCollisions()
    {
        var cpu = UniformCpu(CpuVendor.Intel, "i7 8C/16T", cores: 8, smt: true);
        var devices = new[]
        {
            Dev(DeviceCategory.Gpu, 1, "RTX 4060", GpuClass.Discrete),
            Dev(DeviceCategory.Gpu, 2, "Intel UHD", GpuClass.Integrated),
            Dev(DeviceCategory.UsbXhci, 3, "PCH xHCI", xhciOrigin: XhciControllerOrigin.ChipsetPch, usbEndpoints: 3),
            Dev(DeviceCategory.UsbXhci, 4, "CPU Direct xHCI", xhciOrigin: XhciControllerOrigin.CpuDirect, usbEndpoints: 1),
            Dev(DeviceCategory.Network, 5, "Realtek GbE")
        };

        var plan = new UnifiedOptimizationPlanner().BuildPlan("dualgpu", OptimizationProfile.Standard, cpu, devices, new Dictionary<string, StateValue>());
        var map = CoreMapAnalyzer.BuildFromPlannedDecisions(cpu, plan);
        Assert.Equal(0, map.CollisionCoreCount);

        var cpuUsb = plan.Decisions.Single(d => d.FriendlyName == "CPU Direct xHCI");
        var pchUsb = plan.Decisions.Single(d => d.FriendlyName == "PCH xHCI");
        Assert.NotEqual(cpuUsb.AssignedLogicalCpus[0], pchUsb.AssignedLogicalCpus[0]);
    }

    [Fact]
    public void CppcEventParser_NewestBootWinsRegardlessOfEventOrder()
    {
        const string oldBootXml = """
            <Event>
              <System><TimeCreated SystemTime="2026-01-01T10:00:00.0000000Z"/></System>
              <EventData>
                <Data Name="Group">0</Data>
                <Data Name="Number">2</Data>
                <Data Name="NominalPerformance">100</Data>
                <Data Name="HighestPerformance">120</Data>
              </EventData>
            </Event>
            """;
        const string newBootXml = """
            <Event>
              <System><TimeCreated SystemTime="2026-12-15T10:00:00.0000000Z"/></System>
              <EventData>
                <Data Name="Group">0</Data>
                <Data Name="Number">2</Data>
                <Data Name="NominalPerformance">100</Data>
                <Data Name="HighestPerformance">210</Data>
              </EventData>
            </Event>
            """;

        var ratingsNewestFirst = CppcEventParser.ParseEventXmlRecords([newBootXml, oldBootXml], newestFirst: true);
        Assert.Equal(210, ratingsNewestFirst[(0, 2)].HighestPerformance);

        var ratingsOldestFirst = CppcEventParser.ParseEventXmlRecords([oldBootXml, newBootXml], newestFirst: false);
        Assert.Equal(210, ratingsOldestFirst[(0, 2)].HighestPerformance);
    }

    [Theory]
    [InlineData(OptimizationProfile.Standard)]
    [InlineData(OptimizationProfile.Compact)]
    [InlineData(OptimizationProfile.Competitive)]
    public void AuditAfterApply_WithCpu4Reserved_HasNoFalseDrift(OptimizationProfile profile)
    {
        var cpu = UniformCpu(CpuVendor.Intel, "i7-10700KF", 8, true);
        var devices = OwnerHardwareDevices();
        var reserved = ReservedCpuSetsProvider.BuildSnapshot(cpu, StateValue.Binary(BitConverter.GetBytes(0x10UL)));
        var planner = new UnifiedOptimizationPlanner();
        var plan = planner.BuildPlan("test", profile, cpu, devices, new Dictionary<string, StateValue>(), reserved);
        var after = plan.ExecutionPlan.Entries.ToDictionary(e => e.Target.CanonicalId, e => e.Proposed);
        var audit = AutoAuditEngine.Generate(planner, profile, cpu, devices, after, reserved);
        Assert.Equal(5, audit.AlignedDevices);
        Assert.Equal(0, audit.DriftDevices);
        Assert.False(planner.BuildPlan("verify", profile, cpu, devices, after, reserved).ExecutionPlan.HasWork);
        Assert.DoesNotContain(plan.Decisions.SelectMany(d => d.AssignedLogicalCpus), i => i is 4 or 5);
    }
}
