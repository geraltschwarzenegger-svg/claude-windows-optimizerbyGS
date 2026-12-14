using System.Globalization;
using System.Management;
using System.Text.RegularExpressions;
using Exovance.Core;
using Exovance.Diagnostics.Cpu;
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
    IReadOnlyDictionary<string, StateValue> CurrentRegistryStates);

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
        var usb = _usbProvider.Inspect();
        var nics = new WindowsNetworkDriverInspector(cpu.IsHybrid).Inspect();

        var devices = new List<PciDeviceSnapshot>();
        var seenInstances = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        // 1. Add xHCI controllers (enriched with live IRQ vectors)
        foreach (var xhci in usb.Controllers)
        {
            var liveIrq = LiveIrqResourceParser.ReadForDevice(xhci.InstanceId);
            var enrichedXhci = xhci with { LiveIrqVectors = liveIrq.Vectors };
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
                XhciDetails: enrichedXhci));
        }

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
                NetworkDetails: nic));
        }

        // 3. Scan PCI GPUs, Audio controllers, and Storage (NVMe/AHCI) controllers
        ScanAdditionalPciClasses(devices, seenInstances);

        // 4. Snapshot exact current registry states for every discovered PCI device (so PlanDiff & Stale-Check have real ground truth!)
        var currentStates = CaptureCurrentRegistryStates(devices);

        var sortedDevices = devices
            .OrderBy(d => d.Category)
            .ThenBy(d => d.FriendlyName, StringComparer.OrdinalIgnoreCase)
            .ToList();

        return new HardwareSystemSnapshot(DateTimeOffset.UtcNow, cpu, usb, nics, sortedDevices, currentStates);
    }

    private static void ScanAdditionalPciClasses(List<PciDeviceSnapshot> devices, HashSet<string> seenInstances)
    {
        try
        {
            using var searcher = new ManagementObjectSearcher(
                "SELECT DeviceID, Name, PNPClass, Service FROM Win32_PnPEntity WHERE DeviceID LIKE 'PCI\\\\VEN_%' AND (PNPClass='Display' OR PNPClass='MEDIA' OR PNPClass='SCSIAdapter' OR PNPClass='HDC')");
            using var results = searcher.Get();

            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    var id = obj["DeviceID"]?.ToString();
                    if (string.IsNullOrWhiteSpace(id) || !seenInstances.Add(id))
                    {
                        continue;
                    }

                    var name = obj["Name"]?.ToString() ?? id;
                    var pnpClass = obj["PNPClass"]?.ToString() ?? string.Empty;
                    var (ven, dev, _) = XhciInstanceIdParser.ParsePciIds(id);
                    var loc = ReadPciLocation(id);

                    DeviceCategory cat;
                    GpuClass gpuClass = GpuClass.Unknown;
                    if (pnpClass.Equals("Display", StringComparison.OrdinalIgnoreCase))
                    {
                        cat = DeviceCategory.Gpu;
                        gpuClass = GpuClassifier.Classify(id, name, ven, loc);
                    }
                    else if (pnpClass.Equals("MEDIA", StringComparison.OrdinalIgnoreCase))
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
                    int? msiLimit = msiLimitVal.Kind == StateValueKind.Dword ? (int)msiLimitVal.DwordValue!.Value : null;
                    var policy = policyVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPolicy), (int)policyVal.DwordValue!.Value)
                        ? (IrqPolicy)policyVal.DwordValue.Value
                        : IrqPolicy.MachineDefault;
                    var prio = prioVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPriority), (int)prioVal.DwordValue!.Value)
                        ? (IrqPriority)prioVal.DwordValue.Value
                        : IrqPriority.Undefined;

                    var msiCap = cat == DeviceCategory.Audio ? MsiCapability.Msi : MsiCapability.MsiX;

                    devices.Add(new PciDeviceSnapshot(
                        id.ToUpperInvariant(),
                        name,
                        cat,
                        gpuClass,
                        ven,
                        dev,
                        loc,
                        msiCap,
                        msiEnabled,
                        msiLimit,
                        null,
                        SupportsIntx: true,
                        liveIrq.Vectors,
                        AffinityGroup: 0,
                        maskVal.TryAsAffinityMask(),
                        policy,
                        prio,
                        PowerSavingSupportState.Unsupported));
                }
            }
        }
        catch
        {
            // Keep partial device scan cleanly if WMI is restricted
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

            // Also capture exact NIC RSS class-key registry states for physical adapters
            if (d.NetworkDetails is { IsVirtual: false, ClassRegistryPath: not null } nic)
            {
                string[] rssValues = ["*RSS", "*RSSProfile", "*RssBaseProcNumber", "*RssMaxProcNumber", "*NumRssQueues", "*MaxRssProcessors"];
                foreach (var rv in rssValues)
                {
                    var rt = new SettingTarget(d.InstanceId, nic.ClassRegistryPath, rv, OperationKind.NetworkRssValue);
                    map[rt.CanonicalId] = WindowsRegistryStateStore.ReadHklmValue(rt.KeyPath, rt.ValueName);
                }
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
