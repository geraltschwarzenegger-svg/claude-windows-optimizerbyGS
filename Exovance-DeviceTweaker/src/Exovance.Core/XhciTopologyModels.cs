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
    IReadOnlyList<UsbEndpointNode> Children)
{
    public string VidPid => $"{VendorId:X4}:{ProductId:X4}";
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
    IReadOnlyList<XhciDiagnosticFinding> Findings)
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
