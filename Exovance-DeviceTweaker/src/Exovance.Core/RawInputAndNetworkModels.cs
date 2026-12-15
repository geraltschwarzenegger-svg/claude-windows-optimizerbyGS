namespace Exovance.Core;

public enum PollingRateTier
{
    Idle = 0,
    Hz125 = 125,
    Hz250 = 250,
    Hz500 = 500,
    Hz1000 = 1000,
    Hz2000 = 2000,
    Hz4000 = 4000,
    Hz8000 = 8000
}

public sealed record RawInputDeviceTelemetry(
    nint DeviceHandle,
    string DevicePath,
    string? PnpInstanceId,
    string FriendlyName,
    string? BoundXhciInstanceId,
    string? BoundXhciName,
    bool IsSourceVerified,
    double EffectiveHz,
    double PeakHz,
    double MedianIntervalMs,
    double P95IntervalMs,
    double P99IntervalMs,
    double JitterMs,
    long TotalSamples,
    long BatchedPacketsCount,
    long ZeroDeltaFilteredCount,
    PollingRateTier StableTier,
    DateTimeOffset LastActiveUtc);

public sealed record RawInputSnapshot(
    DateTimeOffset CapturedAtUtc,
    bool IsRunning,
    IReadOnlyList<RawInputDeviceTelemetry> Devices);

public interface IRawInputMonitor : IDisposable
{
    event Action<RawInputSnapshot>? SnapshotUpdated;
    bool IsRunning { get; }
    void StartMonitoring();
    void StopMonitoring();
    RawInputSnapshot GetSnapshot();
}

public enum NetworkDriverModel
{
    NetAdapterCx,
    Ndis6,
    LegacyNdis,
    Virtual,
    Unknown
}

public sealed record RssState(
    bool? Enabled,
    int? Profile,
    int? BaseProcessor,
    int? MaxProcessor,
    int? NumQueues,
    int? MaxProcessors,
    IReadOnlyList<int>? ActiveIndirectionProcessors = null);

public sealed record NetworkAdapterSnapshot(
    string InstanceId,
    string InterfaceGuid,
    string FriendlyName,
    string DriverFileName,
    string DriverVersion,
    NetworkDriverModel DriverModel,
    string DriverModelEvidence,
    bool IsVirtual,
    string? VirtualReason,
    bool IsModdedDriverLikely,
    RssState RegistryRss,
    RssState? LiveCimRss,
    bool HasRssDrift,
    IReadOnlyList<string> RssDriftDetails,
    PowerSavingSupportState PowerSavingState,
    MsiCapability MsiCapability,
    bool MsiEnabled,
    int? MsiLimit,
    int? MsiMaxSupported,
    bool SupportsIntx,
    int AffinityGroup,
    ulong? AffinityMask,
    IrqPolicy IrqPolicy,
    IrqPriority IrqPriority,
    string? ClassRegistryPath = null);

public interface INetworkDriverInspector
{
    IReadOnlyList<NetworkAdapterSnapshot> Inspect();
}

public sealed record PciDeviceSnapshot(
    string InstanceId,
    string FriendlyName,
    DeviceCategory Category,
    GpuClass GpuClass,
    ushort VendorId,
    ushort DeviceId,
    PciLocationInfo Location,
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
    XhciControllerSnapshot? XhciDetails = null,
    NetworkAdapterSnapshot? NetworkDetails = null,
    string? IrqEvidence = null,
    string? IrqSource = null,
    int? IrqDescriptors = null);
