using System.Management;
using System.Runtime.InteropServices;
using System.Text;
using Exovance.Core;
using Exovance.Windows;
using Microsoft.Win32;

namespace Exovance.Diagnostics.Xhci;

public sealed class WindowsXhciTopologyProvider : IUsbTopologyProvider
{
    public sealed record HubPortIoctlInfo(
        int PortNumber,
        ushort VendorId,
        ushort ProductId,
        bool IsHub,
        UsbNegotiatedSpeed OperatingSpeed,
        UsbNegotiatedSpeed MaxCapableSpeed,
        bool IsDowngraded,
        string? DriverKeyName,
        string? IoctlProductString,
        double? DescriptorMaxPollingHz);

    public UsbTopologySnapshot Inspect()
    {
        var controllers = new List<XhciControllerSnapshot>();
        var ioctlPorts = ProbeAllUsbHubPortsViaIoctl();

        try
        {
            using var searcher = new ManagementObjectSearcher(
                "SELECT DeviceID, Name, Service, PNPClass FROM Win32_PnPEntity WHERE Service='USBXHCI'");
            using var results = searcher.Get();

            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    var instanceId = obj["DeviceID"]?.ToString();
                    if (string.IsNullOrWhiteSpace(instanceId) ||
                        !instanceId.StartsWith("PCI\\", StringComparison.OrdinalIgnoreCase))
                    {
                        continue;
                    }

                    var friendlyName = obj["Name"]?.ToString() ?? "USB xHCI Host Controller";
                    var snapshot = InspectSingleController(instanceId, friendlyName, ioctlPorts);
                    controllers.Add(snapshot);
                }
            }
        }
        catch
        {
            // Fallback to empty controller list if WMI is restricted
        }

        var (enriched, globalFindings) = XhciDiagnosticsAnalyzer.Analyze(controllers);
        return new UsbTopologySnapshot(DateTimeOffset.UtcNow, enriched, globalFindings);
    }

    private static List<(string XhciInstanceId, HubPortIoctlInfo Info)> ProbeAllUsbHubPortsViaIoctl()
    {
        var list = new List<(string, HubPortIoctlInfo)>();
        try
        {
            var hubPaths = NativeSetupApi.EnumerateDeviceInterfacePaths(NativeSetupApi.GuidDevInterfaceUsbHub);
            foreach (var hubPath in hubPaths)
            {
                var hubPnp = XhciInstanceIdParser.TryDeviceInterfacePathToPnpInstanceId(hubPath);
                if (string.IsNullOrWhiteSpace(hubPnp)) continue;

                var ancestors = NativeCfgMgrAndUsbApi.WalkAncestorChain(hubPnp, maxDepth: 10);
                var xhciId = ancestors.FirstOrDefault(a => a.StartsWith("PCI\\VEN_", StringComparison.OrdinalIgnoreCase))?.ToUpperInvariant();
                if (string.IsNullOrWhiteSpace(xhciId)) continue;

                using var handle = NativeCfgMgrAndUsbApi.OpenDeviceHandle(hubPath);
                if (handle.IsInvalid) continue;

                var nodeInfo = new byte[76];
                if (!NativeCfgMgrAndUsbApi.TryDeviceIoControl(handle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeInformation, nodeInfo, out uint niBytes) || niBytes < 8)
                {
                    continue;
                }

                int portCount = Math.Clamp((int)nodeInfo[6], 0, 32);
                for (int port = 1; port <= portCount; port++)
                {
                    var v1Buf = new byte[512];
                    BitConverter.GetBytes(port).CopyTo(v1Buf, 0);
                    if (!NativeCfgMgrAndUsbApi.TryDeviceIoControl(handle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeConnectionInfoV1, v1Buf, out uint v1Bytes) || v1Bytes < 35)
                    {
                        continue;
                    }

                    int connStatus = BitConverter.ToInt32(v1Buf, 31);
                    if (connStatus != 1) continue;

                    ushort vid = BitConverter.ToUInt16(v1Buf, 12);
                    ushort pid = BitConverter.ToUInt16(v1Buf, 14);
                    byte iProductIdx = v1Buf[19];
                    byte currentConfigVal = v1Buf[22];
                    bool isHub = v1Buf[24] != 0;

                    var operating = v1Buf[23] switch
                    {
                        0 => UsbNegotiatedSpeed.LowSpeed,
                        1 => UsbNegotiatedSpeed.FullSpeed12Mbps,
                        2 => UsbNegotiatedSpeed.HighSpeed480Mbps,
                        3 => UsbNegotiatedSpeed.SuperSpeed5Gbps,
                        _ => UsbNegotiatedSpeed.Unknown
                    };

                    var v2Buf = new byte[16];
                    BitConverter.GetBytes(port).CopyTo(v2Buf, 0);
                    BitConverter.GetBytes(16).CopyTo(v2Buf, 4);
                    BitConverter.GetBytes(
                        NativeCfgMgrAndUsbApi.UsbProtocol110 |
                        NativeCfgMgrAndUsbApi.UsbProtocol200 |
                        NativeCfgMgrAndUsbApi.UsbProtocol300).CopyTo(v2Buf, 8);

                    var maxCapable = operating;
                    bool downgraded = false;

                    if (NativeCfgMgrAndUsbApi.TryDeviceIoControl(handle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeConnectionInfoV2, v2Buf, out uint v2Bytes) && v2Bytes >= 16)
                    {
                        uint flags = BitConverter.ToUInt32(v2Buf, 12);
                        bool opSsp = (flags & NativeCfgMgrAndUsbApi.DeviceIsOperatingAtSuperSpeedPlusOrHigher) != 0;
                        bool capSsp = (flags & NativeCfgMgrAndUsbApi.DeviceIsSuperSpeedPlusCapableOrHigher) != 0;
                        bool opSs = (flags & NativeCfgMgrAndUsbApi.DeviceIsOperatingAtSuperSpeedOrHigher) != 0;
                        bool capSs = (flags & NativeCfgMgrAndUsbApi.DeviceIsSuperSpeedCapableOrHigher) != 0;

                        if (opSsp) operating = UsbNegotiatedSpeed.SuperSpeedPlus10Gbps;
                        else if (opSs && operating < UsbNegotiatedSpeed.SuperSpeed5Gbps) operating = UsbNegotiatedSpeed.SuperSpeed5Gbps;

                        if (capSsp)
                        {
                            maxCapable = UsbNegotiatedSpeed.SuperSpeedPlus10Gbps;
                            if (!opSsp) downgraded = true;
                        }
                        else if (capSs)
                        {
                            maxCapable = UsbNegotiatedSpeed.SuperSpeed5Gbps;
                            if (!opSs) downgraded = true;
                        }
                    }

                    string? driverKey = TryReadPortDriverKeyName(handle, port);
                    string? ioctlProd = iProductIdx > 0 ? TryReadUsbStringDescriptor(handle, port, iProductIdx) : null;
                    double? descHz = currentConfigVal > 0 ? TryReadMaxInterruptPollingHz(handle, port, currentConfigVal, operating) : null;

                    if (vid != 0)
                    {
                        list.Add((xhciId, new HubPortIoctlInfo(port, vid, pid, isHub, operating, maxCapable, downgraded, driverKey, ioctlProd, descHz)));
                    }
                }
            }
        }
        catch
        {
            // Graceful fallback when IOCTL probing is restricted
        }

        return list;
    }

    private static string? TryReadPortDriverKeyName(Microsoft.Win32.SafeHandles.SafeFileHandle hubHandle, int port)
    {
        var buf = new byte[512];
        BitConverter.GetBytes(port).CopyTo(buf, 0);
        if (!NativeCfgMgrAndUsbApi.TryDeviceIoControl(hubHandle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeConnectionDriverKeyName, buf, out uint ret) || ret <= 10)
        {
            return null;
        }

        int charBytes = Math.Min((int)ret - 8, buf.Length - 8);
        if (charBytes <= 2) return null;
        var s = Encoding.Unicode.GetString(buf, 8, charBytes).TrimEnd('\0').Trim();
        return string.IsNullOrWhiteSpace(s) ? null : s;
    }

    private static string? TryReadUsbStringDescriptor(Microsoft.Win32.SafeHandles.SafeFileHandle hubHandle, int port, byte stringIndex)
    {
        // USB_DESCRIPTOR_REQUEST: ConnectionIndex(0..3), SetupPacket(4..11), Data(12..)
        var buf = new byte[276];
        BitConverter.GetBytes(port).CopyTo(buf, 0);
        buf[4] = 0x80; // Device-to-host
        buf[5] = 0x06; // GET_DESCRIPTOR
        buf[6] = stringIndex;
        buf[7] = 0x03; // USB_STRING_DESCRIPTOR_TYPE
        BitConverter.GetBytes((ushort)0x0409).CopyTo(buf, 8); // en-US LANGID
        BitConverter.GetBytes((ushort)256).CopyTo(buf, 10);

        if (!NativeCfgMgrAndUsbApi.TryDeviceIoControl(hubHandle, NativeCfgMgrAndUsbApi.IoctlUsbGetDescriptorFromNodeConnection, buf, out uint ret) || ret < 16)
        {
            return null;
        }

        byte bLength = buf[12];
        byte bType = buf[13];
        if (bType != 0x03 || bLength <= 2 || 12 + bLength > ret) return null;
        var str = Encoding.Unicode.GetString(buf, 14, bLength - 2).TrimEnd('\0').Trim();
        return string.IsNullOrWhiteSpace(str) ? null : str;
    }

    private static double? TryReadMaxInterruptPollingHz(
        Microsoft.Win32.SafeHandles.SafeFileHandle hubHandle,
        int port,
        byte configValue,
        UsbNegotiatedSpeed speed)
    {
        var buf = new byte[524];
        BitConverter.GetBytes(port).CopyTo(buf, 0);
        buf[4] = 0x80;
        buf[5] = 0x06;
        buf[6] = (byte)Math.Max(0, configValue - 1);
        buf[7] = 0x02; // USB_CONFIGURATION_DESCRIPTOR_TYPE
        BitConverter.GetBytes((ushort)512).CopyTo(buf, 10);

        if (!NativeCfgMgrAndUsbApi.TryDeviceIoControl(hubHandle, NativeCfgMgrAndUsbApi.IoctlUsbGetDescriptorFromNodeConnection, buf, out uint ret) || ret < 21)
        {
            return null;
        }

        int end = Math.Min((int)ret, buf.Length);
        int pos = 12;
        double maxHz = 0.0;

        while (pos + 2 <= end)
        {
            byte len = buf[pos];
            byte dtype = buf[pos + 1];
            if (len < 2 || pos + len > end) break;

            // USB_ENDPOINT_DESCRIPTOR (type 0x05, length >= 7)
            if (dtype == 0x05 && len >= 7)
            {
                byte epAddr = buf[pos + 2];
                byte attrs = buf[pos + 3];
                byte bInterval = buf[pos + 6];
                bool isInterruptIn = (epAddr & 0x80) != 0 && (attrs & 0x03) == 0x03;

                if (isInterruptIn && bInterval >= 1)
                {
                    double hz = speed >= UsbNegotiatedSpeed.HighSpeed480Mbps
                        ? 8000.0 / (1 << (Math.Clamp((int)bInterval, 1, 16) - 1))
                        : 1000.0 / bInterval;
                    if (hz > maxHz && hz <= 8000.0)
                    {
                        maxHz = hz;
                    }
                }
            }

            pos += len;
        }

        return maxHz > 0 ? maxHz : null;
    }

    private static XhciControllerSnapshot InspectSingleController(
        string instanceId,
        string friendlyName,
        List<(string XhciInstanceId, HubPortIoctlInfo Info)> ioctlPorts)
    {
        var (ven, dev, subsys) = XhciInstanceIdParser.ParsePciIds(instanceId);
        var location = ReadPciLocation(instanceId);
        var origin = XhciOriginClassifier.Classify(ven, dev, location, friendlyName);

        // Read registry MSI & Affinity state (read-only)
        var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{instanceId}";
        var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
        var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";

        var msiSupportedVal = WindowsRegistryStateStore.ReadHklmValue(msiKey, "MSISupported");
        var msiLimitVal = WindowsRegistryStateStore.ReadHklmValue(msiKey, "MessageNumberLimit");
        var policyVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "DevicePolicy");
        var prioVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "DevicePriority");
        var maskVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "AssignmentSetOverride");

        bool msiEnabled = msiSupportedVal.Kind == StateValueKind.Dword && msiSupportedVal.DwordValue == 1;
        int? msiLimit = msiLimitVal.Kind == StateValueKind.Dword ? (int)msiLimitVal.DwordValue!.Value : null;
        var policy = policyVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPolicy), (int)policyVal.DwordValue!.Value)
            ? (IrqPolicy)policyVal.DwordValue.Value
            : IrqPolicy.MachineDefault;
        var priority = prioVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPriority), (int)prioVal.DwordValue!.Value)
            ? (IrqPriority)prioVal.DwordValue.Value
            : IrqPriority.Undefined;

        var rootPorts = EnumerateConnectedDevicesViaPnp(instanceId, ioctlPorts);
        bool isUnused = rootPorts.Count == 0 || rootPorts.All(p => p.IsHub && p.Children.Count == 0);
        double? maxMouseHz = rootPorts
            .Where(p => p.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle && p.LivePollingHz.HasValue)
            .Select(p => p.LivePollingHz)
            .Max();

        return new XhciControllerSnapshot(
            instanceId.ToUpperInvariant(),
            friendlyName,
            ven,
            dev,
            subsys,
            location,
            "USBXHCI.SYS",
            ReadDriverVersion(enumBase),
            origin.Origin,
            origin.Evidence,
            origin.TypicalMaxSpeed,
            MsiCapability.MsiX, // xHCI 1.0+ controllers natively support MSI/MSI-X
            msiEnabled,
            msiLimit,
            null,
            SupportsIntx: true,
            Array.Empty<int>(),
            AffinityGroup: 0,
            maskVal.TryAsAffinityMask(),
            policy,
            priority,
            ReadPowerSavingState(instanceId),
            null,
            XhciDiagnosticsAnalyzer.ImodUserModeHonestNote,
            TotalRootPorts: Math.Max(rootPorts.Count, 0),
            RootPortDevices: rootPorts,
            DetectedMaxPollingHz: maxMouseHz,
            IsUnused: isUnused,
            Findings: Array.Empty<XhciDiagnosticFinding>());
    }

    /// <summary>
    /// Queries a USB Root Hub or External Hub via IOCTL_USB_GET_NODE_CONNECTION_INFO_V1 and V2
    /// to obtain negotiated speed, device capability, and SuperSpeedPlus downgrade status.
    /// </summary>
    public static (UsbNegotiatedSpeed OperatingSpeed, UsbNegotiatedSpeed MaxCapableSpeed, bool IsDowngraded)
        QueryPortSpeedViaIoctl(string hubSymbolicLink, int portNumber)
    {
        if (string.IsNullOrWhiteSpace(hubSymbolicLink) || portNumber <= 0)
        {
            return (UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false);
        }

        var path = hubSymbolicLink.StartsWith(@"\\.\", StringComparison.Ordinal) ||
                   hubSymbolicLink.StartsWith(@"\\?\", StringComparison.Ordinal)
            ? hubSymbolicLink
            : @"\\.\" + hubSymbolicLink;

        using var handle = NativeCfgMgrAndUsbApi.OpenDeviceHandle(path);
        if (handle.IsInvalid)
        {
            return (UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false);
        }

        // 1. V1 EX: USB_NODE_CONNECTION_INFORMATION_EX (35 bytes minimum + pipe list)
        var v1Buf = new byte[512];
        BitConverter.GetBytes(portNumber).CopyTo(v1Buf, 0);
        UsbNegotiatedSpeed operating = UsbNegotiatedSpeed.Unknown;

        if (NativeCfgMgrAndUsbApi.TryDeviceIoControl(handle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeConnectionInfoV1, v1Buf, out uint v1Bytes) &&
            v1Bytes >= 35)
        {
            // Speed byte sits at offset 23 in USB_NODE_CONNECTION_INFORMATION_EX:
            // 0 = LowSpeed (1.5 Mbps), 1 = FullSpeed (12 Mbps), 2 = HighSpeed (480 Mbps), 3 = SuperSpeed (5 Gbps+)
            byte rawSpeed = v1Buf[23];
            operating = rawSpeed switch
            {
                0 => UsbNegotiatedSpeed.LowSpeed,
                1 => UsbNegotiatedSpeed.FullSpeed12Mbps,
                2 => UsbNegotiatedSpeed.HighSpeed480Mbps,
                3 => UsbNegotiatedSpeed.SuperSpeed5Gbps,
                _ => UsbNegotiatedSpeed.Unknown
            };
        }

        // 2. V2 EX_V2: USB_NODE_CONNECTION_INFORMATION_EX_V2 (16 bytes)
        // [0..3] ConnectionIndex, [4..7] Length (16), [8..11] SupportedUsbProtocols, [12..15] Flags
        var v2Buf = new byte[16];
        BitConverter.GetBytes(portNumber).CopyTo(v2Buf, 0);
        BitConverter.GetBytes(16).CopyTo(v2Buf, 4);
        BitConverter.GetBytes(
            NativeCfgMgrAndUsbApi.UsbProtocol110 |
            NativeCfgMgrAndUsbApi.UsbProtocol200 |
            NativeCfgMgrAndUsbApi.UsbProtocol300).CopyTo(v2Buf, 8);

        UsbNegotiatedSpeed maxCapable = operating;
        bool downgraded = false;

        if (NativeCfgMgrAndUsbApi.TryDeviceIoControl(handle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeConnectionInfoV2, v2Buf, out uint v2Bytes) &&
            v2Bytes >= 16)
        {
            uint flags = BitConverter.ToUInt32(v2Buf, 12);
            bool opSsp = (flags & NativeCfgMgrAndUsbApi.DeviceIsOperatingAtSuperSpeedPlusOrHigher) != 0;
            bool capSsp = (flags & NativeCfgMgrAndUsbApi.DeviceIsSuperSpeedPlusCapableOrHigher) != 0;
            bool opSs = (flags & NativeCfgMgrAndUsbApi.DeviceIsOperatingAtSuperSpeedOrHigher) != 0;
            bool capSs = (flags & NativeCfgMgrAndUsbApi.DeviceIsSuperSpeedCapableOrHigher) != 0;

            if (opSsp)
            {
                operating = UsbNegotiatedSpeed.SuperSpeedPlus10Gbps;
            }
            else if (opSs && operating < UsbNegotiatedSpeed.SuperSpeed5Gbps)
            {
                operating = UsbNegotiatedSpeed.SuperSpeed5Gbps;
            }

            if (capSsp)
            {
                maxCapable = UsbNegotiatedSpeed.SuperSpeedPlus10Gbps;
                if (!opSsp)
                {
                    downgraded = true;
                }
            }
            else if (capSs)
            {
                maxCapable = UsbNegotiatedSpeed.SuperSpeed5Gbps;
                if (!opSs)
                {
                    downgraded = true;
                }
            }
        }

        return (operating, maxCapable, downgraded);
    }

    private static List<UsbEndpointNode> EnumerateConnectedDevicesViaPnp(
        string xhciInstanceId,
        List<(string XhciInstanceId, HubPortIoctlInfo Info)> ioctlPorts)
    {
        var nodes = new List<UsbEndpointNode>();
        var controllerPorts = ioctlPorts
            .Where(x => x.XhciInstanceId.Equals(xhciInstanceId, StringComparison.OrdinalIgnoreCase))
            .Select(x => x.Info)
            .ToList();

        try
        {
            using var searcher = new ManagementObjectSearcher(
                "SELECT DeviceID, Name, Manufacturer, Service FROM Win32_PnPEntity WHERE DeviceID LIKE 'USB\\\\VID_%'");
            using var results = searcher.Get();
            int portIndex = 1;

            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    var devId = obj["DeviceID"]?.ToString();
                    if (string.IsNullOrWhiteSpace(devId)) continue;
                    if (devId.Contains("&MI_", StringComparison.OrdinalIgnoreCase)) continue;

                    var ancestors = NativeCfgMgrAndUsbApi.WalkAncestorChain(devId, maxDepth: 12);
                    if (!ancestors.Any(a => a.Equals(xhciInstanceId, StringComparison.OrdinalIgnoreCase)))
                    {
                        continue;
                    }

                    int hubDepth = Math.Max(0, ancestors.Count(a =>
                        a.StartsWith("USB\\", StringComparison.OrdinalIgnoreCase) &&
                        !a.StartsWith("USB\\ROOT_HUB", StringComparison.OrdinalIgnoreCase) &&
                        !a.Equals(devId, StringComparison.OrdinalIgnoreCase)));

                    var wmiName = obj["Name"]?.ToString() ?? devId;
                    var mfg = obj["Manufacturer"]?.ToString() ?? string.Empty;
                    var svc = obj["Service"]?.ToString() ?? string.Empty;
                    var (vid, pid) = XhciInstanceIdParser.ParseUsbIds(devId);

                    // 1:1 DriverKeyName match first (eliminates duplicate VID:PID port collisions), falling back to VID:PID
                    string? devDriverKey = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(devId, in NativeCfgMgrAndUsbApi.DevPkeyDriver);
                    var ioctlInfo = (!string.IsNullOrWhiteSpace(devDriverKey)
                        ? controllerPorts.FirstOrDefault(p => string.Equals(p.DriverKeyName, devDriverKey, StringComparison.OrdinalIgnoreCase))
                        : null)
                        ?? controllerPorts.FirstOrDefault(p => p.VendorId == vid && p.ProductId == pid);

                    // Tier 1 + Tier 2 + Tier 3 USB hardware name & role resolution!
                    string? busReported = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(devId, in NativeCfgMgrAndUsbApi.DevPkeyBusReportedDeviceDesc);
                    var descendants = NativeCfgMgrAndUsbApi.WalkDescendants(devId, maxDepth: 4);
                    var resolved = UsbCompositeDeviceResolver.Resolve(
                        wmiName,
                        busReported,
                        ioctlInfo?.IoctlProductString,
                        svc,
                        ioctlInfo?.DescriptorMaxPollingHz,
                        descendants);

                    int actualPort = ioctlInfo?.PortNumber ?? portIndex++;
                    var opSpeed = ioctlInfo?.OperatingSpeed ?? UsbNegotiatedSpeed.Unknown;
                    var maxSpeed = ioctlInfo?.MaxCapableSpeed ?? UsbNegotiatedSpeed.Unknown;
                    bool isDowngraded = ioctlInfo?.IsDowngraded ?? false;

                    nodes.Add(new UsbEndpointNode(
                        actualPort,
                        hubDepth,
                        resolved.DisplayName,
                        mfg,
                        vid,
                        pid,
                        devId.ToUpperInvariant(),
                        resolved.Role,
                        opSpeed,
                        maxSpeed,
                        IsSpeedDowngraded: isDowngraded,
                        IsHub: resolved.Role == UsbDeviceRole.Hub,
                        IsComposite: svc.Equals("usbccgp", StringComparison.OrdinalIgnoreCase),
                        LivePollingHz: ioctlInfo?.DescriptorMaxPollingHz,
                        PowerSavingState: PowerSavingSupportState.Unknown,
                        Children: Array.Empty<UsbEndpointNode>()));
                }
            }
        }
        catch
        {
            // Return partial findings cleanly
        }

        return nodes;
    }

    private static PciLocationInfo ReadPciLocation(string instanceId)
    {
        var enumKey = $@"SYSTEM\CurrentControlSet\Enum\{instanceId}";
        var locInfo = WindowsRegistryStateStore.ReadHklmValue(enumKey, "LocationInformation");
        return locInfo.Kind == StateValueKind.Text
            ? XhciInstanceIdParser.ParsePciLocationInformation(locInfo.StringValue)
            : new PciLocationInfo(0, -1, -1, -1);
    }

    private static string ReadDriverVersion(string enumBase)
    {
        try
        {
            var driverRel = WindowsRegistryStateStore.ReadHklmValue(enumBase, "Driver");
            if (driverRel.Kind == StateValueKind.Text && !string.IsNullOrWhiteSpace(driverRel.StringValue))
            {
                var ver = WindowsRegistryStateStore.ReadHklmValue(
                    $@"SYSTEM\CurrentControlSet\Control\Class\{driverRel.StringValue}",
                    "DriverVersion");
                if (ver.Kind == StateValueKind.Text && !string.IsNullOrWhiteSpace(ver.StringValue))
                {
                    return ver.StringValue;
                }
            }
        }
        catch
        {
            // Ignore
        }

        return "Unknown";
    }

    private static PowerSavingSupportState ReadPowerSavingState(string instanceId)
    {
        try
        {
            var escaped = instanceId.Replace(@"\", @"\\", StringComparison.Ordinal);
            using var searcher = new ManagementObjectSearcher(
                @"root\wmi",
                $"SELECT Enable FROM MSPower_DeviceEnable WHERE InstanceName LIKE '{escaped}%'");
            using var results = searcher.Get();
            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    if (obj["Enable"] is bool enabled)
                    {
                        return enabled ? PowerSavingSupportState.Enabled : PowerSavingSupportState.Disabled;
                    }
                }
            }

            return PowerSavingSupportState.Unsupported;
        }
        catch
        {
            return PowerSavingSupportState.Unknown;
        }
    }
}
