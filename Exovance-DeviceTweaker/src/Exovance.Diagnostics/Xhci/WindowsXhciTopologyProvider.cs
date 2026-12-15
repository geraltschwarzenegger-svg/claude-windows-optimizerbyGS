using System.Globalization;
using System.Management;
using System.Text;
using Exovance.Core;
using Exovance.Diagnostics.Drivers;
using Exovance.Windows;

namespace Exovance.Diagnostics.Xhci;

public sealed record RawUsbPortProbe(
    int PortNumber,
    UsbConnectionStatus ConnectionStatus,
    ushort VendorId,
    ushort ProductId,
    bool IsHub,
    UsbNegotiatedSpeed OperatingSpeed,
    UsbNegotiatedSpeed MaxCapableSpeed,
    bool IsDowngraded,
    string? DriverKeyName,
    string? IoctlProductString,
    double? DescriptorMaxPollingHz,
    string? ExternalHubSymbolicLink = null,
    int? ErrorCode = null,
    string? ErrorDetail = null,
    RawUsbHubProbe? DownstreamHub = null);

public sealed record RawUsbHubProbe(
    string HubName,
    string? PnpInstanceId,
    string? SymbolicLink,
    bool IsRootHub,
    int TotalPorts,
    IReadOnlyList<RawUsbPortProbe> Ports,
    string? DiagnosticError = null);

public sealed record PnpUsbDeviceMetadata(
    string InstanceId,
    string Name,
    string Manufacturer,
    string Service,
    string? DriverKeyName,
    string? BusReportedDesc,
    uint? ProblemCode,
    IReadOnlyList<NativeCfgMgrAndUsbApi.DevNodeDescendantInfo> Descendants,
    DeviceDriverDetails? DriverDetails = null);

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

    private readonly IReadOnlyDictionary<string, WmiSignedDriverRecord>? _preloadedSignedDrivers;
    private readonly string? _wmiSignedError;

    public WindowsXhciTopologyProvider(
        IReadOnlyDictionary<string, WmiSignedDriverRecord>? preloadedSignedDrivers = null,
        string? wmiSignedError = null)
    {
        _preloadedSignedDrivers = preloadedSignedDrivers;
        _wmiSignedError = wmiSignedError;
    }

    public UsbTopologySnapshot Inspect()
    {
        var controllers = new List<XhciControllerSnapshot>();
        var rootHubLinksByXhci = DiscoverRootHubSymbolicLinks();
        var usbDevices = NativeCfgMgrAndUsbApi.EnumeratePresentDevices("USB");

        foreach (var dev in NativeCfgMgrAndUsbApi.EnumeratePresentDevices("PCI"))
        {
            if (!dev.Service.Equals("USBXHCI", StringComparison.OrdinalIgnoreCase)) continue;
            controllers.Add(InspectSingleController(dev.Id, dev.Name, rootHubLinksByXhci, usbDevices));
        }

        var (enriched, globalFindings) = XhciDiagnosticsAnalyzer.Analyze(controllers);
        return new UsbTopologySnapshot(DateTimeOffset.UtcNow, enriched, globalFindings);
    }

    /// <summary>
    /// Follows Microsoft USBView enum.c: enumerates GUID_DEVINTERFACE_USB_HOST_CONTROLLER
    /// and queries IOCTL_USB_GET_ROOT_HUB_NAME, falling back to GUID_DEVINTERFACE_USB_HUB ancestor lookup.
    /// </summary>
    private static Dictionary<string, string> DiscoverRootHubSymbolicLinks()
    {
        var map = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);

        try
        {
            foreach (var hcdPath in NativeSetupApi.EnumerateDeviceInterfacePaths(NativeSetupApi.GuidDevInterfaceUsbHostController))
            {
                try
                {
                    var hcdPnp = XhciInstanceIdParser.TryDeviceInterfacePathToPnpInstanceId(hcdPath);
                    if (string.IsNullOrWhiteSpace(hcdPnp)) continue;

                    using var hcdHandle = NativeCfgMgrAndUsbApi.OpenDeviceHandle(hcdPath);
                    if (hcdHandle.IsInvalid) continue;

                    var rootHubName = NativeCfgMgrAndUsbApi.TryGetRootHubSymbolicLink(hcdHandle);
                    if (!string.IsNullOrWhiteSpace(rootHubName))
                    {
                        string symLink = NormalizeDevicePath(rootHubName);
                        map[hcdPnp.ToUpperInvariant()] = symLink;
                    }
                }
                catch
                {
                    // Isolate single HCD failure
                }
            }
        }
        catch
        {
            // Fall through to hub-interface discovery
        }

        try
        {
            foreach (var hubPath in NativeSetupApi.EnumerateDeviceInterfacePaths(NativeSetupApi.GuidDevInterfaceUsbHub))
            {
                try
                {
                    var hubPnp = XhciInstanceIdParser.TryDeviceInterfacePathToPnpInstanceId(hubPath);
                    if (string.IsNullOrWhiteSpace(hubPnp) ||
                        !hubPnp.StartsWith(@"USB\ROOT_HUB", StringComparison.OrdinalIgnoreCase))
                    {
                        continue;
                    }

                    var ancestors = NativeCfgMgrAndUsbApi.WalkAncestorChain(hubPnp, maxDepth: 6);
                    var xhciId = ancestors.FirstOrDefault(a => a.StartsWith(@"PCI\VEN_", StringComparison.OrdinalIgnoreCase))?.ToUpperInvariant();
                    if (!string.IsNullOrWhiteSpace(xhciId))
                    {
                        map.TryAdd(xhciId, hubPath);
                    }
                }
                catch
                {
                    // Isolate single hub failure
                }
            }
        }
        catch
        {
            // Graceful fallback when SetupAPI hub enumeration is restricted
        }

        return map;
    }

    private static RawUsbHubProbe? ProbeHubRecursive(
        string symbolicLink,
        bool isRootHub,
        string fallbackHubName,
        int depth,
        HashSet<string> visitedLinks)
    {
        if (depth > 7 || string.IsNullOrWhiteSpace(symbolicLink)) return null;
        string normalizedLink = NormalizeDevicePath(symbolicLink);
        if (!visitedLinks.Add(normalizedLink)) return null;

        string? hubPnp = XhciInstanceIdParser.TryDeviceInterfacePathToPnpInstanceId(normalizedLink);
        using var handle = NativeCfgMgrAndUsbApi.OpenDeviceHandle(normalizedLink);
        if (handle.IsInvalid)
        {
            int err = System.Runtime.InteropServices.Marshal.GetLastWin32Error();
            return new RawUsbHubProbe(fallbackHubName, hubPnp, normalizedLink, isRootHub, 0, Array.Empty<RawUsbPortProbe>(),
                $"Could not open hub handle (Win32 error {err}).");
        }

        var nodeInfo = new byte[76];
        if (!NativeCfgMgrAndUsbApi.TryDeviceIoControl(handle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeInformation, nodeInfo, out uint niBytes) || niBytes < 8)
        {
            int err = System.Runtime.InteropServices.Marshal.GetLastWin32Error();
            return new RawUsbHubProbe(fallbackHubName, hubPnp, normalizedLink, isRootHub, 0, Array.Empty<RawUsbPortProbe>(),
                $"IOCTL_USB_GET_NODE_INFORMATION failed (Win32 error {err}).");
        }

        int portCount = nodeInfo[6];
        var ports = new List<RawUsbPortProbe>(portCount);

        for (int port = 1; port <= portCount; port++)
        {
            // Isolate every port so a single corrupted descriptor or IOCTL error never drops sibling ports (T09).
            try
            {
                var v1Buf = new byte[512];
                BitConverter.GetBytes(port).CopyTo(v1Buf, 0);
                if (!NativeCfgMgrAndUsbApi.TryDeviceIoControl(handle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeConnectionInfoV1, v1Buf, out uint v1Bytes) || v1Bytes < 35)
                {
                    int err = System.Runtime.InteropServices.Marshal.GetLastWin32Error();
                    ports.Add(new RawUsbPortProbe(port, UsbConnectionStatus.Unknown, 0, 0, false,
                        UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null,
                        ErrorCode: err, ErrorDetail: $"IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX failed (Win32 {err})."));
                    continue;
                }

                int rawStatus = BitConverter.ToInt32(v1Buf, 31);
                var connStatus = Enum.IsDefined(typeof(UsbConnectionStatus), rawStatus)
                    ? (UsbConnectionStatus)rawStatus
                    : UsbConnectionStatus.Unknown;

                if (connStatus == UsbConnectionStatus.NoDeviceConnected)
                {
                    ports.Add(new RawUsbPortProbe(port, UsbConnectionStatus.NoDeviceConnected, 0, 0, false,
                        UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null));
                    continue;
                }

                ushort vid = BitConverter.ToUInt16(v1Buf, 12);
                ushort pid = BitConverter.ToUInt16(v1Buf, 14);
                byte iProductIdx = v1Buf[19];
                byte currentConfigVal = v1Buf[22];
                bool isHub = v1Buf[24] != 0;

                var operating = connStatus != UsbConnectionStatus.DeviceConnected ? UsbNegotiatedSpeed.Unknown : v1Buf[23] switch
                {
                    0 => UsbNegotiatedSpeed.LowSpeed,
                    1 => UsbNegotiatedSpeed.FullSpeed12Mbps,
                    2 => UsbNegotiatedSpeed.HighSpeed480Mbps,
                    3 => UsbNegotiatedSpeed.SuperSpeed5Gbps,
                    _ => UsbNegotiatedSpeed.Unknown
                };

                var maxCapable = operating;
                bool downgraded = false;

                if (connStatus == UsbConnectionStatus.DeviceConnected)
                {
                    var v2Buf = new byte[16];
                    BitConverter.GetBytes(port).CopyTo(v2Buf, 0);
                    BitConverter.GetBytes(16).CopyTo(v2Buf, 4);
                    BitConverter.GetBytes(
                        NativeCfgMgrAndUsbApi.UsbProtocol110 |
                        NativeCfgMgrAndUsbApi.UsbProtocol200 |
                        NativeCfgMgrAndUsbApi.UsbProtocol300).CopyTo(v2Buf, 8);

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
                }

                string? driverKey = TryReadPortDriverKeyName(handle, port);
                string? ioctlProd = connStatus == UsbConnectionStatus.DeviceConnected && iProductIdx > 0
                    ? TryReadUsbStringDescriptor(handle, port, iProductIdx)
                    : null;
                double? descHz = connStatus == UsbConnectionStatus.DeviceConnected && currentConfigVal > 0
                    ? TryReadMaxInterruptPollingHz(handle, port, currentConfigVal, operating)
                    : null;

                int? errorCode = null;
                string? errorDetail = null;
                if (connStatus != UsbConnectionStatus.DeviceConnected)
                {
                    errorCode = rawStatus;
                    errorDetail = DescribeConnectionError(connStatus, vid, pid);
                }
                else if (vid == 0 && pid != 0)
                {
                    errorCode = (int)UsbConnectionStatus.DeviceFailedEnumeration;
                    errorDetail = $"Invalid USB descriptor ({vid:X4}:{pid:X4}).";
                }

                string? extHubLink = null;
                RawUsbHubProbe? childHub = null;
                if (isHub && connStatus == UsbConnectionStatus.DeviceConnected)
                {
                    extHubLink = NativeCfgMgrAndUsbApi.TryGetExternalHubSymbolicLink(handle, port);
                    if (!string.IsNullOrWhiteSpace(extHubLink))
                    {
                        childHub = ProbeHubRecursive(extHubLink, isRootHub: false,
                            ioctlProd ?? $"External USB Hub (Port {port})", depth + 1, visitedLinks);
                    }
                }

                ports.Add(new RawUsbPortProbe(
                    port, connStatus, vid, pid, isHub, operating, maxCapable, downgraded,
                    driverKey, ioctlProd, descHz, extHubLink, errorCode, errorDetail, childHub));
            }
            catch (Exception ex)
            {
                ports.Add(new RawUsbPortProbe(port, UsbConnectionStatus.Unknown, 0, 0, false,
                    UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false, null, null, null,
                    ErrorCode: -1, ErrorDetail: $"Port probe error: {ex.GetType().Name}"));
            }
        }

        return new RawUsbHubProbe(fallbackHubName, hubPnp, normalizedLink, isRootHub, portCount, ports);
    }

    /// <summary>
    /// Pure deterministic USB tree builder (unit-testable for T08 &amp; T09):
    /// transforms recursive IOCTL hub probes + PnP metadata into a full UsbHubNode tree
    /// and hierarchical UsbEndpointNode list without colliding identical devices or losing failed ports.
    /// </summary>
    public static (UsbHubNode? RootHub, IReadOnlyList<UsbEndpointNode> RootEndpoints) BuildHubTreeFromProbes(
        RawUsbHubProbe? rootProbe,
        IReadOnlyList<PnpUsbDeviceMetadata> pnpDevicesUnderController)
    {
        ArgumentNullException.ThrowIfNull(pnpDevicesUnderController);

        var pnpByDriverKey = new Dictionary<string, PnpUsbDeviceMetadata>(StringComparer.OrdinalIgnoreCase);
        foreach (var p in pnpDevicesUnderController)
        {
            if (!string.IsNullOrWhiteSpace(p.DriverKeyName))
            {
                pnpByDriverKey[p.DriverKeyName] = p;
            }
        }

        var matchedPnpIds = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        UsbHubNode BuildHub(RawUsbHubProbe probe, int depth, string pathPrefix, out List<UsbEndpointNode> directEndpoints)
        {
            var slots = new List<UsbPortSlot>(probe.Ports.Count);
            directEndpoints = new List<UsbEndpointNode>();

            foreach (var p in probe.Ports)
            {
                string portPath = string.IsNullOrEmpty(pathPrefix)
                    ? $"RH.P{p.PortNumber}"
                    : $"{pathPrefix} -> H{depth}.P{p.PortNumber}";

                if (p.ConnectionStatus == UsbConnectionStatus.NoDeviceConnected)
                {
                    slots.Add(new UsbPortSlot(p.PortNumber, portPath, UsbConnectionStatus.NoDeviceConnected));
                    continue;
                }

                // Strict identity match by DriverKeyName first so two identical mice (same VID:PID) stay cleanly separated (T08).
                PnpUsbDeviceMetadata? pnp = null;
                if (!string.IsNullOrWhiteSpace(p.DriverKeyName) && pnpByDriverKey.TryGetValue(p.DriverKeyName, out var byKey))
                {
                    pnp = byKey;
                    matchedPnpIds.Add(byKey.InstanceId);
                }
                else if (p.ConnectionStatus != UsbConnectionStatus.DeviceConnected || (p.VendorId == 0 && p.ProductId != 0))
                {
                    // Failed enumeration devices (e.g. USB\VID_0000&PID_0002) often have no DriverKeyName in IOCTL;
                    // match an unclaimed failed PnP devnode with matching VID/PID or ProblemCode > 0.
                    pnp = pnpDevicesUnderController.FirstOrDefault(d =>
                        !matchedPnpIds.Contains(d.InstanceId) &&
                        ((d.ProblemCode is > 0) || d.InstanceId.Contains("VID_0000", StringComparison.OrdinalIgnoreCase)));
                    if (pnp is not null) matchedPnpIds.Add(pnp.InstanceId);
                }

                UsbHubNode? childHubNode = null;
                List<UsbEndpointNode> childEndpoints = [];
                if (p.DownstreamHub is not null)
                {
                    childHubNode = BuildHub(p.DownstreamHub, depth + 1, portPath, out childEndpoints);
                }

                ushort finalVid = p.VendorId;
                ushort finalPid = p.ProductId;
                if (finalVid == 0 && finalPid == 0 && pnp is not null)
                {
                    (finalVid, finalPid) = XhciInstanceIdParser.ParseUsbIds(pnp.InstanceId);
                }

                string rawName = pnp?.Name
                    ?? p.IoctlProductString
                    ?? (p.ConnectionStatus != UsbConnectionStatus.DeviceConnected
                        ? $"Unknown USB Device ({finalVid:X4}:{finalPid:X4}) [{p.ConnectionStatus}]"
                        : p.IsHub ? $"USB Hub ({finalVid:X4}:{finalPid:X4})" : $"USB Device ({finalVid:X4}:{finalPid:X4})");

                var resolved = pnp is not null
                    ? UsbCompositeDeviceResolver.Resolve(
                        pnp.Name, pnp.BusReportedDesc, p.IoctlProductString, pnp.Service, p.DescriptorMaxPollingHz, pnp.Descendants)
                    : new ResolvedUsbEndpointIdentity(
                        rawName,
                        p.IsHub ? UsbDeviceRole.Hub : UsbDeviceRole.Other);

                var finalRole = p.IsHub ? UsbDeviceRole.Hub : resolved.Role;
                int? errCode = p.ErrorCode ?? (pnp?.ProblemCode is > 0 ? (int)pnp.ProblemCode.Value : null);
                string? errDetail = p.ErrorDetail ?? (pnp?.ProblemCode is > 0 ? $"PnP Problem Code {pnp.ProblemCode.Value}" : null);

                var endpoint = new UsbEndpointNode(
                    PortNumber: p.PortNumber,
                    HubDepth: depth,
                    DeviceName: resolved.DisplayName,
                    Manufacturer: pnp?.Manufacturer ?? string.Empty,
                    VendorId: finalVid,
                    ProductId: finalPid,
                    InstanceId: pnp?.InstanceId.ToUpperInvariant() ?? $"USB\\PORT_{portPath.Replace(" -> ", "_", StringComparison.Ordinal)}",
                    Role: finalRole,
                    NegotiatedSpeed: p.OperatingSpeed,
                    MaxSupportedSpeed: p.MaxCapableSpeed,
                    IsSpeedDowngraded: p.IsDowngraded,
                    IsHub: p.IsHub,
                    IsComposite: pnp?.Service.Equals("usbccgp", StringComparison.OrdinalIgnoreCase) == true,
                    LivePollingHz: null,
                    PowerSavingState: PowerSavingSupportState.Unknown,
                    Children: childEndpoints,
                    PortPath: portPath,
                    ConnectionStatus: p.ConnectionStatus,
                    DescriptorErrorCode: errCode,
                    DescriptorErrorDetail: errDetail,
                    DriverKeyName: p.DriverKeyName ?? pnp?.DriverKeyName,
                    DriverServiceName: pnp?.Service,
                    DriverDetails: pnp?.DriverDetails,
                    DescriptorMaxPollingHz: p.DescriptorMaxPollingHz);

                directEndpoints.Add(endpoint);
                slots.Add(new UsbPortSlot(p.PortNumber, portPath, p.ConnectionStatus, errCode, errDetail, endpoint, childHubNode));
            }

            return new UsbHubNode(
                probe.HubName,
                probe.PnpInstanceId,
                probe.SymbolicLink,
                probe.IsRootHub,
                depth,
                Math.Max(probe.TotalPorts, slots.Count),
                slots,
                probe.DiagnosticError);
        }

        UsbHubNode? rootHubNode = null;
        var rootEndpoints = new List<UsbEndpointNode>();

        if (rootProbe is not null)
        {
            rootHubNode = BuildHub(rootProbe, depth: 0, pathPrefix: string.Empty, out rootEndpoints);
        }

        // Reconcile any PnP USB devices under this xHCI not matched via IOCTL (e.g. restricted handle or PnP-only failed 0000:0002).
        // Unknown port uses -1 (NEVER 0! — T09).
        foreach (var pnp in pnpDevicesUnderController)
        {
            if (matchedPnpIds.Contains(pnp.InstanceId)) continue;
            var (vid, pid) = XhciInstanceIdParser.ParseUsbIds(pnp.InstanceId);
            var resolved = UsbCompositeDeviceResolver.Resolve(
                pnp.Name, pnp.BusReportedDesc, null, pnp.Service, null, pnp.Descendants);

            bool isFailed = (pnp.ProblemCode is > 0) || (vid == 0 && pid != 0);
            var connStatus = isFailed ? UsbConnectionStatus.DeviceFailedEnumeration : UsbConnectionStatus.DeviceConnected;
            int? errCode = pnp.ProblemCode is > 0 ? (int)pnp.ProblemCode.Value : (vid == 0 && pid != 0 ? (int)UsbConnectionStatus.DeviceFailedEnumeration : null);
            string? errDetail = isFailed
                ? $"Device descriptor/enumeration error ({vid:X4}:{pid:X4}" + (pnp.ProblemCode is > 0 ? $", PnP Code {pnp.ProblemCode.Value}" : "") + ")."
                : null;

            rootEndpoints.Add(new UsbEndpointNode(
                PortNumber: -1, // Unknown port NEVER becomes 0!
                HubDepth: 0,
                DeviceName: resolved.DisplayName,
                Manufacturer: pnp.Manufacturer,
                VendorId: vid,
                ProductId: pid,
                InstanceId: pnp.InstanceId.ToUpperInvariant(),
                Role: resolved.Role,
                NegotiatedSpeed: UsbNegotiatedSpeed.Unknown,
                MaxSupportedSpeed: UsbNegotiatedSpeed.Unknown,
                IsSpeedDowngraded: false,
                IsHub: resolved.Role == UsbDeviceRole.Hub,
                IsComposite: pnp.Service.Equals("usbccgp", StringComparison.OrdinalIgnoreCase),
                LivePollingHz: null,
                PowerSavingState: PowerSavingSupportState.Unknown,
                Children: Array.Empty<UsbEndpointNode>(),
                PortPath: "Unknown port",
                ConnectionStatus: connStatus,
                DescriptorErrorCode: errCode,
                DescriptorErrorDetail: errDetail,
                DriverKeyName: pnp.DriverKeyName,
                DriverServiceName: pnp.Service,
                DriverDetails: pnp.DriverDetails));
        }

        return (rootHubNode, rootEndpoints);
    }

    private XhciControllerSnapshot InspectSingleController(
        string instanceId,
        string friendlyName,
        Dictionary<string, string> rootHubLinksByXhci,
        IReadOnlyList<NativeCfgMgrAndUsbApi.PresentDevice> usbDevices)
    {
        var (ven, dev, subsys) = XhciInstanceIdParser.ParsePciIds(instanceId);
        var location = ReadPciLocation(instanceId);
        var origin = XhciOriginClassifier.Classify(ven, dev, location, friendlyName);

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

        // Collect all PnP USB devices belonging to this xHCI controller (including VID_0000&PID_0002 descriptor failures!)
        var pnpMeta = CollectPnpUsbMetadataForController(instanceId, usbDevices);

        RawUsbHubProbe? rootProbe = null;
        if (rootHubLinksByXhci.TryGetValue(instanceId, out var rootHubLink))
        {
            var visited = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            rootProbe = ProbeHubRecursive(rootHubLink, isRootHub: true, $"{friendlyName} Root Hub", depth: 0, visited);
        }

        var (rootHubNode, rootEndpoints) = BuildHubTreeFromProbes(rootProbe, pnpMeta);
        var flatAll = rootEndpoints.SelectMany(FlattenNode).ToList();
        bool isUnused = flatAll.Count == 0 || flatAll.All(p => p.IsHub && p.Children.Count == 0);
        int totalPhysicalRootPorts = rootHubNode?.TotalPorts ?? rootEndpoints.Count;

        var caps = NativeCfgMgrAndUsbApi.ReadInterruptCapabilities(instanceId);
        var driverDetails = DeviceDriverInspector.InspectDevice(instanceId, "USBXHCI", _preloadedSignedDrivers, _wmiSignedError);

        return new XhciControllerSnapshot(
            instanceId.ToUpperInvariant(),
            friendlyName,
            ven,
            dev,
            subsys,
            location,
            driverDetails.SysFileName ?? "USBXHCI.SYS",
            driverDetails.PackageVersion ?? ReadDriverVersion(enumBase),
            origin.Origin,
            origin.Evidence,
            origin.TypicalMaxSpeed,
            caps.Capability,
            msiEnabled,
            msiLimit,
            caps.Maximum,
            caps.SupportsIntx,
            Array.Empty<int>(),
            AffinityGroup: 0,
            maskVal.TryAsAffinityMask(),
            policy,
            priority,
            ReadPowerSavingState(instanceId),
            null,
            XhciDiagnosticsAnalyzer.ImodUserModeHonestNote,
            TotalRootPorts: totalPhysicalRootPorts,
            RootPortDevices: rootEndpoints,
            DetectedMaxPollingHz: null,
            IsUnused: isUnused,
            Findings: Array.Empty<XhciDiagnosticFinding>(),
            RootHub: rootHubNode,
            DriverDetails: driverDetails);
    }

    private List<PnpUsbDeviceMetadata> CollectPnpUsbMetadataForController(
        string xhciInstanceId,
        IReadOnlyList<NativeCfgMgrAndUsbApi.PresentDevice> usbDevices)
    {
        var list = new List<PnpUsbDeviceMetadata>();
        foreach (var dev in usbDevices)
        {
            var devId = dev.Id;
            if (devId.StartsWith(@"USB\ROOT_HUB", StringComparison.OrdinalIgnoreCase)) continue;
            if (devId.Contains("&MI_", StringComparison.OrdinalIgnoreCase)) continue;
            if (!devId.StartsWith(@"USB\VID_", StringComparison.OrdinalIgnoreCase)) continue;

            var ancestors = NativeCfgMgrAndUsbApi.WalkAncestorChain(devId, maxDepth: 12);
            if (!ancestors.Any(a => a.Equals(xhciInstanceId, StringComparison.OrdinalIgnoreCase)))
            {
                continue;
            }

            string? driverKey = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(devId, in NativeCfgMgrAndUsbApi.DevPkeyDriver);
            string? busReported = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(devId, in NativeCfgMgrAndUsbApi.DevPkeyBusReportedDeviceDesc);
            uint? problemCode = NativeCfgMgrAndUsbApi.TryGetDevNodeUInt32Property(devId, in NativeCfgMgrAndUsbApi.DevPkeyProblemCode);
            var descendants = NativeCfgMgrAndUsbApi.WalkDescendants(devId, maxDepth: 4);
            var driverDetails = DeviceDriverInspector.InspectDevice(devId, dev.Service, _preloadedSignedDrivers, _wmiSignedError);

            list.Add(new PnpUsbDeviceMetadata(
                devId, dev.Name, dev.Manufacturer, dev.Service,
                driverKey, busReported, problemCode, descendants, driverDetails));
        }

        return list;
    }

    private static IEnumerable<UsbEndpointNode> FlattenNode(UsbEndpointNode node)
    {
        yield return node;
        foreach (var child in node.Children)
        {
            foreach (var sub in FlattenNode(child))
            {
                yield return sub;
            }
        }
    }

    private static string DescribeConnectionError(UsbConnectionStatus status, ushort vid, ushort pid) => status switch
    {
        UsbConnectionStatus.DeviceFailedEnumeration => $"Device descriptor/enumeration failure ({vid:X4}:{pid:X4})",
        UsbConnectionStatus.DeviceGeneralFailure => $"USB general port failure ({vid:X4}:{pid:X4})",
        UsbConnectionStatus.DeviceCausedOvercurrent => "USB overcurrent detected on port",
        UsbConnectionStatus.DeviceNotEnoughPower => "Not enough USB bus power for device",
        UsbConnectionStatus.DeviceNotEnoughBandwidth => "Not enough USB host controller bandwidth",
        UsbConnectionStatus.DeviceHubNestedTooDeeply => "USB hub nested too deeply (>5 tiers)",
        UsbConnectionStatus.DeviceInLegacyHub => "Device in unsupported legacy hub",
        UsbConnectionStatus.DeviceEnumerating => "Device currently enumerating",
        UsbConnectionStatus.DeviceReset => "Device port in reset state",
        _ => $"USB connection status {status} ({vid:X4}:{pid:X4})"
    };

    private static string NormalizeDevicePath(string link) =>
        link.StartsWith(@"\\.\", StringComparison.Ordinal) || link.StartsWith(@"\\?\", StringComparison.Ordinal)
            ? link
            : @"\\.\" + link;

    private static string? TryReadPortDriverKeyName(Microsoft.Win32.SafeHandles.SafeFileHandle hubHandle, int port)
    {
        var buf = new byte[512];
        BitConverter.GetBytes(port).CopyTo(buf, 0);
        if (!NativeCfgMgrAndUsbApi.TryDeviceIoControl(hubHandle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeConnectionDriverKeyName, buf, out uint ret) || ret <= 10)
        {
            return null;
        }

        int charBytes = Math.Min((int)ret - 8, buf.Length - 8);
        uint actualLength = BitConverter.ToUInt32(buf, 4);
        if (actualLength > ret || actualLength <= 10 || charBytes <= 2) return null;
        var s = Encoding.Unicode.GetString(buf, 8, charBytes).TrimEnd('\0').Trim();
        return string.IsNullOrWhiteSpace(s) ? null : s;
    }

    private static string? TryReadUsbStringDescriptor(Microsoft.Win32.SafeHandles.SafeFileHandle hubHandle, int port, byte stringIndex)
    {
        var buf = new byte[276];
        BitConverter.GetBytes(port).CopyTo(buf, 0);
        buf[4] = 0x80; // Device-to-host
        buf[5] = 0x06; // GET_DESCRIPTOR
        buf[6] = stringIndex;
        buf[7] = 0x03; // USB_STRING_DESCRIPTOR_TYPE
        BitConverter.GetBytes((ushort)0x0409).CopyTo(buf, 8);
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

    public static (UsbNegotiatedSpeed OperatingSpeed, UsbNegotiatedSpeed MaxCapableSpeed, bool IsDowngraded)
        QueryPortSpeedViaIoctl(string hubSymbolicLink, int portNumber)
    {
        if (string.IsNullOrWhiteSpace(hubSymbolicLink) || portNumber <= 0)
        {
            return (UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false);
        }

        using var handle = NativeCfgMgrAndUsbApi.OpenDeviceHandle(NormalizeDevicePath(hubSymbolicLink));
        if (handle.IsInvalid)
        {
            return (UsbNegotiatedSpeed.Unknown, UsbNegotiatedSpeed.Unknown, false);
        }

        var v1Buf = new byte[512];
        BitConverter.GetBytes(portNumber).CopyTo(v1Buf, 0);
        UsbNegotiatedSpeed operating = UsbNegotiatedSpeed.Unknown;

        if (NativeCfgMgrAndUsbApi.TryDeviceIoControl(handle, NativeCfgMgrAndUsbApi.IoctlUsbGetNodeConnectionInfoV1, v1Buf, out uint v1Bytes) &&
            v1Bytes >= 35)
        {
            operating = v1Buf[23] switch
            {
                0 => UsbNegotiatedSpeed.LowSpeed,
                1 => UsbNegotiatedSpeed.FullSpeed12Mbps,
                2 => UsbNegotiatedSpeed.HighSpeed480Mbps,
                3 => UsbNegotiatedSpeed.SuperSpeed5Gbps,
                _ => UsbNegotiatedSpeed.Unknown
            };
        }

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

        return (operating, maxCapable, downgraded);
    }

    public static HubPortIoctlInfo? MatchPort(
        IReadOnlyList<HubPortIoctlInfo> ports, string? driverKey, ushort vendorId, ushort productId)
    {
        ArgumentNullException.ThrowIfNull(ports);
        if (string.IsNullOrWhiteSpace(driverKey)) return null;
        HubPortIoctlInfo? match = null;
        foreach (var port in ports)
        {
            if (port.VendorId != vendorId || port.ProductId != productId ||
                !string.Equals(port.DriverKeyName, driverKey, StringComparison.OrdinalIgnoreCase)) continue;
            if (match is not null) return null;
            match = port;
        }
        return match;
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
            searcher.Options.Timeout = TimeSpan.FromSeconds(3);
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
