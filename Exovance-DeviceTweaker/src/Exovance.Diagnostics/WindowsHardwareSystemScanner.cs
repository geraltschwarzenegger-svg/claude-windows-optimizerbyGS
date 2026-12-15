using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Diagnostics.Drivers;
using Exovance.Diagnostics.Irq;
using Exovance.Diagnostics.Network;
using Exovance.Diagnostics.Xhci;
using Exovance.Windows;

namespace Exovance.Diagnostics;

public sealed record HardwareSystemSnapshot(
    DateTimeOffset CapturedAtUtc,
    CpuTopologySnapshot Cpu,
    UsbTopologySnapshot Usb,
    IReadOnlyList<NetworkAdapterSnapshot> NetworkAdapters,
    IReadOnlyList<PciDeviceSnapshot> Devices,
    IReadOnlyDictionary<string, StateValue> CurrentRegistryStates,
    ReservedCpuSetSnapshot? ReservedCpuSets = null);

public interface IHardwareSystemScanner
{
    HardwareSystemSnapshot Scan();
}

public sealed class WindowsHardwareSystemScanner : IHardwareSystemScanner
{
    private readonly ICpuTopologyProvider _cpuProvider;
    private readonly IUsbTopologyProvider _usbProvider;

    public WindowsHardwareSystemScanner(
        ICpuTopologyProvider? cpuProvider = null,
        IUsbTopologyProvider? usbProvider = null)
    {
        _cpuProvider = cpuProvider ?? new WindowsCpuTopologyProvider();
        _usbProvider = usbProvider ?? new WindowsXhciTopologyProvider();
    }

    public HardwareSystemSnapshot Scan()
    {
        var cpu = _cpuProvider.Inspect();
        var signedDrivers = DeviceDriverInspector.ReadWmiSignedDriversSafe(out var wmiSignedError);
        var usb = _usbProvider is WindowsXhciTopologyProvider
            ? new WindowsXhciTopologyProvider(signedDrivers, wmiSignedError).Inspect()
            : _usbProvider.Inspect();
        var nics = new WindowsNetworkDriverInspector(cpu.IsHybrid, signedDrivers, wmiSignedError).Inspect();

        var devices = new List<PciDeviceSnapshot>();
        var seenInstances = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        // 1. Add xHCI controllers (enriched with live IRQ vectors)
        var usbControllers = new List<XhciControllerSnapshot>();
        foreach (var xhci in usb.Controllers)
        {
            var liveIrq = LiveIrqResourceParser.ReadForDevice(xhci.InstanceId);
            var enrichedXhci = xhci with { LiveIrqVectors = liveIrq.Vectors };
            usbControllers.Add(enrichedXhci);
            seenInstances.Add(xhci.InstanceId);
            devices.Add(new PciDeviceSnapshot(
                xhci.InstanceId,
                xhci.FriendlyName,
                DeviceCategory.UsbXhci,
                GpuClass.Unknown,
                xhci.VendorId,
                xhci.ProductId,
                xhci.Location,
                xhci.MsiCapability,
                xhci.MsiEnabled,
                xhci.MsiLimit,
                xhci.MsiMaxSupported,
                xhci.SupportsIntx,
                liveIrq.Vectors,
                xhci.AffinityGroup,
                xhci.AffinityMask,
                xhci.IrqPolicy,
                xhci.IrqPriority,
                xhci.PowerSavingState,
                XhciDetails: enrichedXhci, IrqEvidence: liveIrq.Evidence, IrqSource: liveIrq.SourceNote, IrqDescriptors: liveIrq.DescriptorCount,
                DriverDetails: enrichedXhci.DriverDetails));
        }

        usb = usb with { Controllers = usbControllers };

        // 2. Add Network adapters (both physical PCI and virtual for full visibility; virtual strictly read-only)
        foreach (var nic in nics)
        {
            var (ven, dev, _) = XhciInstanceIdParser.ParsePciIds(nic.InstanceId);
            var loc = nic.IsVirtual ? new PciLocationInfo(0, -1, -1, -1) : ReadPciLocation(nic.InstanceId);
            var liveIrq = nic.IsVirtual
                ? new LiveIrqAllocation(false, false, false, Array.Empty<int>(), 0, "Virtual")
                : LiveIrqResourceParser.ReadForDevice(nic.InstanceId);

            seenInstances.Add(nic.InstanceId);
            devices.Add(new PciDeviceSnapshot(
                nic.InstanceId,
                nic.FriendlyName,
                DeviceCategory.Network,
                GpuClass.Unknown,
                ven,
                dev,
                loc,
                nic.MsiCapability,
                nic.MsiEnabled,
                nic.MsiLimit,
                nic.MsiMaxSupported,
                nic.SupportsIntx,
                liveIrq.Vectors,
                nic.AffinityGroup,
                nic.AffinityMask,
                nic.IrqPolicy,
                nic.IrqPriority,
                nic.PowerSavingState,
                NetworkDetails: nic, IrqEvidence: nic.IsVirtual ? null : liveIrq.Evidence, IrqSource: liveIrq.SourceNote, IrqDescriptors: liveIrq.DescriptorCount,
                DriverDetails: nic.DriverDetails));
        }

        // 3. Scan PCI GPUs, Audio controllers, and Storage (NVMe/AHCI) controllers
        ScanAdditionalPciClasses(devices, seenInstances, signedDrivers, wmiSignedError);

        // Label the controller only when there is PCI evidence. HDMI and DP share a GPU audio function.
        foreach (var (d, i) in devices.Select((d, i) => (d, i)).ToArray())
        {
            if (d.Category != DeviceCategory.Audio) continue;
            bool display = devices.Any(g => IsDisplayAudio(d, g));
            string label = display ? "HDMI / DP" : d.Location.Bus == 0 && d.VendorId == 0x8086
                ? "Intel HDA" : $"PCI {d.VendorId:X4}:{d.DeviceId:X4}";
            devices[i] = d with { FriendlyName = $"{d.FriendlyName} · {label}" };
        }

        // 4. Snapshot exact current registry states for every discovered PCI device + ReservedCpuSets
        var currentStates = CaptureCurrentRegistryStates(devices);
        var reservedCpuSets = new ReservedCpuSetsProvider(cpu).Read();
        currentStates[ReservedCpuSetsCodec.CreateTarget().CanonicalId] = reservedCpuSets.ToRegistryStateValue();

        var sortedDevices = devices
            .OrderBy(d => d.Category)
            .ThenBy(d => d.FriendlyName, StringComparer.OrdinalIgnoreCase)
            .ToList();

        return new HardwareSystemSnapshot(DateTimeOffset.UtcNow, cpu, usb, nics, sortedDevices, currentStates, reservedCpuSets);
    }

    public static bool IsDisplayAudio(PciDeviceSnapshot audio, PciDeviceSnapshot gpu) =>
        audio.Category == DeviceCategory.Audio && gpu.Category == DeviceCategory.Gpu &&
        audio.VendorId == gpu.VendorId && audio.Location.Bus >= 0 && audio.Location.Device >= 0 &&
        audio.Location.Function >= 0 && gpu.Location.Function >= 0 &&
        audio.Location.Segment == gpu.Location.Segment && audio.Location.Bus == gpu.Location.Bus &&
        audio.Location.Device == gpu.Location.Device && audio.Location.Function != gpu.Location.Function;

    private static void ScanAdditionalPciClasses(
        List<PciDeviceSnapshot> devices,
        HashSet<string> seenInstances,
        IReadOnlyDictionary<string, WmiSignedDriverRecord> signedDrivers,
        string? wmiSignedError)
    {
        foreach (var device in NativeCfgMgrAndUsbApi.EnumeratePresentDevices("PCI"))
        {
            var id = device.Id;
            var pnpClass = device.Class;
            bool hdAudio = device.Service.Equals("HDAudBus", StringComparison.OrdinalIgnoreCase);
            if (!hdAudio && !pnpClass.Equals("Display", StringComparison.OrdinalIgnoreCase) &&
                !pnpClass.Equals("MEDIA", StringComparison.OrdinalIgnoreCase) &&
                !pnpClass.Equals("SCSIAdapter", StringComparison.OrdinalIgnoreCase) &&
                !pnpClass.Equals("HDC", StringComparison.OrdinalIgnoreCase)) continue;
            if (!seenInstances.Add(id)) continue;

            var name = device.Name;
            var (ven, dev, _) = XhciInstanceIdParser.ParsePciIds(id);
            var loc = ReadPciLocation(id);

            DeviceCategory cat;
            GpuClass gpuClass = GpuClass.Unknown;
            if (pnpClass.Equals("Display", StringComparison.OrdinalIgnoreCase))
            {
                cat = DeviceCategory.Gpu;
                gpuClass = GpuClassifier.Classify(id, name, ven, loc);
            }
            else if (hdAudio || pnpClass.Equals("MEDIA", StringComparison.OrdinalIgnoreCase))
            {
                cat = DeviceCategory.Audio;
            }
            else
            {
                cat = DeviceCategory.Storage;
            }

            var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{id}";
            var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
            var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";

            var msiSupportedVal = WindowsRegistryStateStore.ReadHklmValue(msiKey, "MSISupported");
            var msiLimitVal = WindowsRegistryStateStore.ReadHklmValue(msiKey, "MessageNumberLimit");
            var policyVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "DevicePolicy");
            var prioVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "DevicePriority");
            var maskVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "AssignmentSetOverride");
            var liveIrq = LiveIrqResourceParser.ReadForDevice(id);

            bool msiEnabled = msiSupportedVal.Kind == StateValueKind.Dword && msiSupportedVal.DwordValue == 1;
            int? msiLimit = msiLimitVal.Kind == StateValueKind.Dword && msiLimitVal.DwordValue is > 0 and <= 2048
                ? (int)msiLimitVal.DwordValue.Value
                : null;
            var policy = policyVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPolicy), (int)policyVal.DwordValue!.Value)
                ? (IrqPolicy)policyVal.DwordValue.Value
                : IrqPolicy.MachineDefault;
            var prio = prioVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPriority), (int)prioVal.DwordValue!.Value)
                ? (IrqPriority)prioVal.DwordValue.Value
                : IrqPriority.Undefined;

            var caps = NativeCfgMgrAndUsbApi.ReadInterruptCapabilities(id);
            var drvDetails = DeviceDriverInspector.InspectDevice(id, device.Service, signedDrivers, wmiSignedError);

            devices.Add(new PciDeviceSnapshot(
                id.ToUpperInvariant(),
                name,
                cat,
                gpuClass,
                ven,
                dev,
                loc,
                caps.Capability,
                msiEnabled,
                msiLimit,
                caps.Maximum,
                caps.SupportsIntx,
                liveIrq.Vectors,
                AffinityGroup: 0,
                maskVal.TryAsAffinityMask(),
                policy,
                prio,
                PowerSavingSupportState.Unsupported, IrqEvidence: liveIrq.Evidence, IrqSource: liveIrq.SourceNote, IrqDescriptors: liveIrq.DescriptorCount,
                DriverDetails: drvDetails));
        }
    }

    public static Dictionary<string, StateValue> CaptureCurrentRegistryStates(IReadOnlyList<PciDeviceSnapshot> devices)
    {
        var map = new Dictionary<string, StateValue>(StringComparer.Ordinal);
        foreach (var d in devices)
        {
            if (!d.InstanceId.StartsWith("PCI\\", StringComparison.OrdinalIgnoreCase))
            {
                continue;
            }

            var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{d.InstanceId}";
            var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
            var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";

            var targets = new[]
            {
                new SettingTarget(d.InstanceId, msiKey, "MSISupported"),
                new SettingTarget(d.InstanceId, msiKey, "MessageNumberLimit"),
                new SettingTarget(d.InstanceId, affKey, "DevicePolicy"),
                new SettingTarget(d.InstanceId, affKey, "DevicePriority"),
                new SettingTarget(d.InstanceId, affKey, "AssignmentSetOverride")
            };

            foreach (var t in targets)
            {
                map[t.CanonicalId] = WindowsRegistryStateStore.ReadHklmValue(t.KeyPath, t.ValueName);
            }

            // Also capture exact NIC RSS class-key registry states + DriverVersion baseline guard for physical adapters
            if (d.NetworkDetails is { IsVirtual: false, ClassRegistryPath: not null } nic)
            {
                string[] rssValues = ["*RSS", "*RSSProfile", "*RssBaseProcNumber", "*RssBaseProcGroup", "*RssMaxProcNumber", "*RssMaxProcGroup", "*NumRssQueues", "*MaxRssProcessors"];
                foreach (var rv in rssValues)
                {
                    var rt = new SettingTarget(d.InstanceId, nic.ClassRegistryPath, rv, OperationKind.NetworkRssValue);
                    map[rt.CanonicalId] = WindowsRegistryStateStore.ReadHklmValue(rt.KeyPath, rt.ValueName);
                }

                var driverGuard = new SettingTarget(d.InstanceId, nic.ClassRegistryPath, "DriverVersion", OperationKind.DriverBaselineGuard);
                map[driverGuard.CanonicalId] = WindowsRegistryStateStore.ReadHklmValue(driverGuard.KeyPath, driverGuard.ValueName);
            }
        }

        return map;
    }

    private static PciLocationInfo ReadPciLocation(string instanceId)
    {
        var locInfo = WindowsRegistryStateStore.ReadHklmValue($@"SYSTEM\CurrentControlSet\Enum\{instanceId}", "LocationInformation");
        return locInfo.Kind == StateValueKind.Text
            ? XhciInstanceIdParser.ParsePciLocationInformation(locInfo.StringValue)
            : new PciLocationInfo(0, -1, -1, -1);
    }
}
