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

public enum LiveRssDiagnosticCode
{
    OkOperational,
    OkSystemOrRegistryStore,
    OkUnspecifiedSource,
    CimUnavailable,
    AccessDenied,
    Timeout,
    MissingSource,
    EmptyResponse,
    AdapterNotMatched,
    PartialData
}

public sealed record LiveRssDiagnostic(
    LiveRssDiagnosticCode Code,
    string SourceDescription,
    int? CimSourceValue,
    string? Reason,
    DateTimeOffset QueriedAtUtc,
    long ElapsedMs)
{
    public bool IsOperational => Code == LiveRssDiagnosticCode.OkOperational;
    public bool HasLiveValues => Code is LiveRssDiagnosticCode.OkOperational
        or LiveRssDiagnosticCode.OkSystemOrRegistryStore
        or LiveRssDiagnosticCode.OkUnspecifiedSource
        or LiveRssDiagnosticCode.PartialData;
}

public sealed record RssCapabilities(
    IReadOnlyList<int>? SupportedQueueValues,
    int? MinQueues,
    int? MaxQueues,
    IReadOnlyList<int>? SupportedProfiles,
    bool SupportsBaseProc,
    bool SupportsMaxProc,
    bool SupportsMaxProcessors,
    bool SupportsQueueCount,
    bool SupportsProfile,
    string Evidence)
{
    public bool IsQueueCountAllowed(int queues)
    {
        if (queues <= 0) return false;
        if (SupportedQueueValues is { Count: > 0 })
            return SupportedQueueValues.Contains(queues);
        if (MinQueues.HasValue && queues < MinQueues.Value) return false;
        if (MaxQueues.HasValue && queues > MaxQueues.Value) return false;
        return true;
    }

    public bool IsProfileAllowed(int profile)
    {
        if (SupportedProfiles is { Count: > 0 })
            return SupportedProfiles.Contains(profile);
        return profile is >= 1 and <= 6;
    }
}

public sealed record RssState(
    bool? Enabled,
    int? Profile,
    int? BaseProcessor,
    int? MaxProcessor,
    int? NumQueues,
    int? MaxProcessors,
    IReadOnlyList<int>? ActiveIndirectionProcessors = null,
    int? BaseProcessorGroup = null,
    int? MaxProcessorGroup = null,
    int? NumberOfInterruptMessages = null,
    int? IndirectionTableEntryCount = null,
    IReadOnlyList<string>? IndirectionProcessors = null,
    int? CimSource = null);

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
    string? ClassRegistryPath = null,
    string? NetConnectionName = null,
    LiveRssDiagnostic? LiveRssDiagnostic = null,
    RssCapabilities? RssCapabilities = null,
    DeviceDriverDetails? DriverDetails = null);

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
    int? IrqDescriptors = null,
    DeviceDriverDetails? DriverDetails = null);
