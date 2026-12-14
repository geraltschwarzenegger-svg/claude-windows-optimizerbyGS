using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Optimization;
using Xunit;

namespace Exovance.Tests;

public sealed class UnifiedPlannerAndAuditTests
{
    [Fact]
    public void Homogeneous8C16T_StandardPlan_AlignsWithCleanNonZeroIsolationAndSkipsWireGuard()
    {
        // Synthetic 8C/16T HT topology (shape of Intel i7-10700KF)
        var raw = new List<RawLogicalCpuDescriptor>();
        for (int c = 0; c < 8; c++)
        {
            raw.Add(new RawLogicalCpuDescriptor(0, c * 2, c, 0, 0, 16L * 1024 * 1024, 0));
            raw.Add(new RawLogicalCpuDescriptor(0, (c * 2) + 1, c, 0, 0, 16L * 1024 * 1024, 0));
        }
        var cpu = CpuTopologyBuilder.Build(CpuVendor.Intel, "Synthetic 8C/16T HT", raw, null, "Synthetic");

        var mouseEp = new UsbEndpointNode(1, 0, "Razer Viper V4 Pro", "Razer", 0x1532, 0x00C0,
            @"USB\VID_1532&PID_00C0\1", UsbDeviceRole.Mouse, UsbNegotiatedSpeed.HighSpeed480Mbps, UsbNegotiatedSpeed.HighSpeed480Mbps,
            false, false, false, 4000.0, PowerSavingSupportState.Disabled, Array.Empty<UsbEndpointNode>());

        var xhci = new XhciControllerSnapshot(
            @"PCI\VEN_8086&DEV_06ED\3&11583659&0&A0", "Intel Comet Lake xHCI", 0x8086, 0x06ED, 0,
            new PciLocationInfo(0, 0, 20, 0), "USBXHCI.SYS", "10.0", XhciControllerOrigin.ChipsetPch, "PCH",
            UsbNegotiatedSpeed.SuperSpeedPlus10Gbps, MsiCapability.MsiX, true, null, 8, true,
            Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Disabled, false, "",
            10, [mouseEp], 4000.0, false, Array.Empty<XhciDiagnosticFinding>());

        var realtek = new NetworkAdapterSnapshot(
            @"PCI\VEN_10EC&DEV_8168\4&1234&0&00E0", "{1}", "Realtek PCIe GbE Family Controller", "rtcx21x64.sys", "1168.1",
            NetworkDriverModel.NetAdapterCx, "PE netadaptercx.sys", IsVirtual: false, null, IsModdedDriverLikely: true,
            new RssState(true, 4, 4, 4, 1, 1), null, false, Array.Empty<string>(), PowerSavingSupportState.Unsupported,
            MsiCapability.MsiX, true, null, 4, true, 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal);

        var wireguard = new NetworkAdapterSnapshot(
            @"SWD\WINTUN\{2}", "{2}", "WireGuard Tunnel", "wintun.sys", "0.14",
            NetworkDriverModel.Virtual, "Virtual", IsVirtual: true, "WINTUN", false,
            new RssState(null, null, null, null, null, null), null, false, Array.Empty<string>(), PowerSavingSupportState.Unsupported,
            MsiCapability.None, false, null, null, true, 0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined);

        var devices = new List<PciDeviceSnapshot>
        {
            new(@"PCI\VEN_10DE&DEV_2882\4&1&0&0008", "NVIDIA GeForce RTX 4060", DeviceCategory.Gpu, GpuClass.Discrete, 0x10DE, 0x2882, new PciLocationInfo(0,1,0,0), MsiCapability.MsiX, true, null, 16, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unsupported),
            new(xhci.InstanceId, xhci.FriendlyName, DeviceCategory.UsbXhci, GpuClass.Unknown, 0x8086, 0x06ED, xhci.Location, MsiCapability.MsiX, true, null, 8, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Disabled, XhciDetails: xhci),
            new(realtek.InstanceId, realtek.FriendlyName, DeviceCategory.Network, GpuClass.Unknown, 0x10EC, 0x8168, new PciLocationInfo(0,2,0,0), MsiCapability.MsiX, true, null, 4, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unsupported, NetworkDetails: realtek),
            new(wireguard.InstanceId, wireguard.FriendlyName, DeviceCategory.Network, GpuClass.Unknown, 0, 0, new PciLocationInfo(0,-1,-1,-1), MsiCapability.None, false, null, null, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Undefined, PowerSavingSupportState.Unsupported, NetworkDetails: wireguard),
            new(@"PCI\VEN_1987&DEV_5021\4&9&0&00E8", "NVMe Controller", DeviceCategory.Storage, GpuClass.Unknown, 0x1987, 0x5021, new PciLocationInfo(0,3,0,0), MsiCapability.MsiX, true, null, 16, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unsupported)
        };

        var planner = new UnifiedOptimizationPlanner();
        var plan = planner.BuildPlan("snap-8c16t", OptimizationProfile.Standard, cpu, devices, new Dictionary<string, StateValue>());

        var gpuDec = plan.Decisions.Single(d => d.Category == DeviceCategory.Gpu);
        var usbDec = plan.Decisions.Single(d => d.Category == DeviceCategory.UsbXhci);
        var nicDec = plan.Decisions.Single(d => d.DeviceInstanceId == realtek.InstanceId);
        var wgDec = plan.Decisions.Single(d => d.DeviceInstanceId == wireguard.InstanceId);
        var nvmeDec = plan.Decisions.Single(d => d.Category == DeviceCategory.Storage);

        Assert.Equal([12, 14], gpuDec.AssignedLogicalCpus);
        Assert.Equal([2], usbDec.AssignedLogicalCpus);
        Assert.Equal(IrqPriority.High, usbDec.Priority);
        Assert.Equal([4], nicDec.AssignedLogicalCpus);
        Assert.True(wgDec.Skipped);
        Assert.Empty(nvmeDec.AssignedLogicalCpus); // Storage never pinned to 1 core!
        Assert.DoesNotContain(plan.Decisions.SelectMany(d => d.AssignedLogicalCpus), c => c == 0); // Core 0 protected!

        // AutoAudit must agree 100% when current state matches proposed plan
        var alignedMap = plan.ExecutionPlan.Entries.ToDictionary(e => e.Target.CanonicalId, e => e.Proposed, StringComparer.Ordinal);
        var audit = AutoAuditEngine.Generate(planner, OptimizationProfile.Standard, cpu, devices, alignedMap);
        Assert.Equal(0, audit.DriftDevices);
    }

    [Fact]
    public void DualCcdX3D_CompactProfile_ConsolidatesOffGamingIoAndProtectsVCacheCcd()
    {
        var raw = new List<RawLogicalCpuDescriptor>();
        int idx = 0;
        // CCD0 = V-Cache 96MB (CPUs 0..15), CCD1 = Freq 32MB (CPUs 16..31)
        for (int ccd = 0; ccd < 2; ccd++)
        {
            long l3 = ccd == 0 ? 96L * 1024 * 1024 : 32L * 1024 * 1024;
            for (int c = 0; c < 8; c++)
            {
                int phys = (ccd * 8) + c;
                raw.Add(new RawLogicalCpuDescriptor(0, idx++, phys, 0, ccd, l3, 0));
                raw.Add(new RawLogicalCpuDescriptor(0, idx++, phys, 0, ccd, l3, 0));
            }
        }
        var cpu = CpuTopologyBuilder.Build(CpuVendor.Amd, "AMD Ryzen 9 9950X3D", raw, null, "Synthetic");

        var devices = new List<PciDeviceSnapshot>
        {
            new(@"PCI\VEN_10DE&DEV_2684\4&1&0&0008", "RTX 4090", DeviceCategory.Gpu, GpuClass.Discrete, 0x10DE, 0x2684, new PciLocationInfo(0,1,0,0), MsiCapability.MsiX, true, null, 16, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unsupported),
            new(@"PCI\VEN_1022&DEV_15B6\4&2&0&0041", "USB xHCI 1", DeviceCategory.UsbXhci, GpuClass.Unknown, 0x1022, 0x15B6, new PciLocationInfo(0,14,0,3), MsiCapability.MsiX, true, null, 8, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Disabled),
            new(@"PCI\VEN_8086&DEV_125C\4&3&0&00E0", "Intel I226-V", DeviceCategory.Network, GpuClass.Unknown, 0x8086, 0x125C, new PciLocationInfo(0,5,0,0), MsiCapability.MsiX, true, null, 8, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Disabled),
            new(@"PCI\VEN_1022&DEV_15E3\4&4&0&0046", "HD Audio", DeviceCategory.Audio, GpuClass.Unknown, 0x1022, 0x15E3, new PciLocationInfo(0,14,0,6), MsiCapability.Msi, true, null, 1, true, Array.Empty<int>(), 0, null, IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unsupported)
        };

        var planner = new UnifiedOptimizationPlanner();
        var std = planner.BuildPlan("s1", OptimizationProfile.Standard, cpu, devices, new Dictionary<string, StateValue>());
        var cmp = planner.BuildPlan("s2", OptimizationProfile.Compact, cpu, devices, new Dictionary<string, StateValue>());

        // All assigned CPUs must be on CCD1 (>= 16), protecting V-Cache CCD0 (0..15)
        Assert.All(std.Decisions.SelectMany(d => d.AssignedLogicalCpus), c => Assert.True(c >= 16));
        Assert.All(cmp.Decisions.SelectMany(d => d.AssignedLogicalCpus), c => Assert.True(c >= 16));

        // Compact must use strictly fewer distinct cores than Standard on Dual-CCD!
        int stdCoreCount = std.Decisions.SelectMany(d => d.AssignedLogicalCpus).Distinct().Count();
        int cmpCoreCount = cmp.Decisions.SelectMany(d => d.AssignedLogicalCpus).Distinct().Count();
        Assert.True(cmpCoreCount < stdCoreCount, $"Expected Compact ({cmpCoreCount}) < Standard ({stdCoreCount}) cores on Dual-CCD.");
    }
}
