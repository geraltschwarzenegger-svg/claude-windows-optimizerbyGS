namespace Exovance.Core;

public enum XhciControllerOrigin
{
    CpuDirect,
    ChipsetPch,
    ThunderboltUsb4,
    DiscreteAddIn,
    Virtual,
    Unknown
}

public enum UsbNegotiatedSpeed
{
    Unknown = 0,
    LowSpeed = 1,
    FullSpeed12Mbps = 2,
    HighSpeed480Mbps = 3,
    SuperSpeed5Gbps = 4,
    SuperSpeedPlus10Gbps = 5,
    SuperSpeedPlus20Gbps = 6
}

public enum UsbDeviceRole
{
    Mouse,
    Keyboard,
    GamingDongle,
    Audio,
    Microphone,
    GameController,
    Hub,
    Storage,
    Camera,
    Bluetooth,
    Other,
    AudioDuplex
}

public enum XhciFindingSeverity
{
    Info,
    Warning,
    Critical
}

public sealed record XhciDiagnosticFinding(
    string Code,
    XhciFindingSeverity Severity,
    string Title,
    string Detail,
    string Recommendation);

public enum UsbConnectionStatus
{
    NoDeviceConnected = 0,
    DeviceConnected = 1,
    DeviceFailedEnumeration = 2,
    DeviceGeneralFailure = 3,
    DeviceCausedOvercurrent = 4,
    DeviceNotEnoughPower = 5,
    DeviceNotEnoughBandwidth = 6,
    DeviceHubNestedTooDeeply = 7,
    DeviceInLegacyHub = 8,
    DeviceEnumerating = 9,
    DeviceReset = 10,
    Unknown = 99
}

public sealed record UsbPortSlot(
    int PortNumber,
    string PortPath,
    UsbConnectionStatus ConnectionStatus,
    int? ErrorCode = null,
    string? ErrorDetail = null,
    UsbEndpointNode? ConnectedDevice = null,
    UsbHubNode? DownstreamHub = null)
{
    public bool IsConnectedOrFailed => ConnectionStatus != UsbConnectionStatus.NoDeviceConnected;
    public bool HasError => ConnectionStatus is UsbConnectionStatus.DeviceFailedEnumeration
        or UsbConnectionStatus.DeviceGeneralFailure
        or UsbConnectionStatus.DeviceCausedOvercurrent
        or UsbConnectionStatus.DeviceNotEnoughPower
        or UsbConnectionStatus.DeviceNotEnoughBandwidth
        or UsbConnectionStatus.DeviceHubNestedTooDeeply
        or UsbConnectionStatus.DeviceInLegacyHub
        || ErrorCode is > 0;
}

public sealed record UsbHubNode(
    string HubName,
    string? PnpInstanceId,
    string? SymbolicLink,
    bool IsRootHub,
    int Depth,
    int TotalPorts,
    IReadOnlyList<UsbPortSlot> Ports,
    string? DiagnosticError = null)
{
    public int ConnectedPortCount => Ports.Count(p => p.ConnectionStatus == UsbConnectionStatus.DeviceConnected);
    public int FailedPortCount => Ports.Count(p => p.HasError);
}

public sealed record UsbEndpointNode(
    int PortNumber,
    int HubDepth,
    string DeviceName,
    string Manufacturer,
    ushort VendorId,
    ushort ProductId,
    string InstanceId,
    UsbDeviceRole Role,
    UsbNegotiatedSpeed NegotiatedSpeed,
    UsbNegotiatedSpeed MaxSupportedSpeed,
    bool IsSpeedDowngraded,
    bool IsHub,
    bool IsComposite,
    double? LivePollingHz,
    PowerSavingSupportState PowerSavingState,
    IReadOnlyList<UsbEndpointNode> Children,
    string? PortPath = null,
    UsbConnectionStatus ConnectionStatus = UsbConnectionStatus.DeviceConnected,
    int? DescriptorErrorCode = null,
    string? DescriptorErrorDetail = null,
    string? DriverKeyName = null,
    string? DriverServiceName = null,
    DeviceDriverDetails? DriverDetails = null,
    double? DescriptorMaxPollingHz = null)
{
    public string VidPid => $"{VendorId:X4}:{ProductId:X4}";
    public int? KnownPortNumber => PortNumber > 0 ? PortNumber : null;
    public bool HasDescriptorError =>
        ConnectionStatus is UsbConnectionStatus.DeviceFailedEnumeration
            or UsbConnectionStatus.DeviceGeneralFailure
            or UsbConnectionStatus.DeviceCausedOvercurrent
            or UsbConnectionStatus.DeviceNotEnoughPower
            or UsbConnectionStatus.DeviceNotEnoughBandwidth
            or UsbConnectionStatus.DeviceHubNestedTooDeeply
            or UsbConnectionStatus.DeviceInLegacyHub
        || DescriptorErrorCode is > 0
        || (VendorId == 0 && ProductId is > 0);
}

public sealed record PciLocationInfo(
    int Segment,
    int Bus,
    int Device,
    int Function,
    string? ParentBridgeInstanceId = null,
    string? ParentBridgeDescription = null)
{
    public string FormatBdf() => $"Bus {Bus}, Dev {Device}, Func {Function}";
}

public sealed record XhciControllerSnapshot(
    string InstanceId,
    string FriendlyName,
    ushort VendorId,
    ushort ProductId,
    uint SubsystemId,
    PciLocationInfo Location,
    string DriverName,
    string DriverVersion,
    XhciControllerOrigin Origin,
    string OriginEvidence,
    UsbNegotiatedSpeed MaxControllerSpeed,
    MsiCapability MsiCapability,
    bool MsiEnabled,
    int? MsiLimit,
    int? MsiMaxSupported,
    bool SupportsIntx,
    IReadOnlyList<int> LiveIrqVectors,
    int AffinityGroup,
    ulong? AffinityMask,
    IrqPolicy IrqPolicy,
    IrqPriority IrqPriority,
    PowerSavingSupportState PowerSavingState,
    bool? UsbSelectiveSuspendEnabled,
    string ImodUserModeStatus,
    int TotalRootPorts,
    IReadOnlyList<UsbEndpointNode> RootPortDevices,
    double? DetectedMaxPollingHz,
    bool IsUnused,
    IReadOnlyList<XhciDiagnosticFinding> Findings,
    UsbHubNode? RootHub = null,
    DeviceDriverDetails? DriverDetails = null)
{
    public IEnumerable<UsbEndpointNode> FlattenEndpoints()
    {
        foreach (var node in RootPortDevices)
        {
            yield return node;
            foreach (var child in FlattenRecursive(node.Children))
            {
                yield return child;
            }
        }
    }

    private static IEnumerable<UsbEndpointNode> FlattenRecursive(IReadOnlyList<UsbEndpointNode> nodes)
    {
        foreach (var n in nodes)
        {
            yield return n;
            foreach (var c in FlattenRecursive(n.Children))
            {
                yield return c;
            }
        }
    }

    public bool HasHighRateGamingMouse =>
        (DetectedMaxPollingHz is >= 2000.0) ||
        FlattenEndpoints().Any(e => e.Role is UsbDeviceRole.Mouse or UsbDeviceRole.GamingDongle && e.LivePollingHz is >= 2000.0);
}

public sealed record UsbTopologySnapshot(
    DateTimeOffset CapturedAtUtc,
    IReadOnlyList<XhciControllerSnapshot> Controllers,
    IReadOnlyList<XhciDiagnosticFinding> GlobalFindings);

public interface IUsbTopologyProvider
{
    UsbTopologySnapshot Inspect();
}
