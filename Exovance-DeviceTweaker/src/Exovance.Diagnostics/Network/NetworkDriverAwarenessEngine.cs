using System.Diagnostics;
using System.Globalization;
using System.Management;
using System.Runtime.InteropServices;
using Exovance.Core;
using Exovance.Diagnostics.Drivers;
using Exovance.Windows;

namespace Exovance.Diagnostics.Network;

public sealed record RawCimRssRecord(
    string? InstanceIdGuid,
    string? Name,
    string? InterfaceDescription,
    int? Source,
    bool? Enabled,
    int? Profile,
    int? BaseProcessorNumber,
    int? BaseProcessorGroup,
    int? MaxProcessorNumber,
    int? MaxProcessorGroup,
    int? NumberOfReceiveQueues,
    int? MaxProcessors,
    int? NumberOfInterruptMessages,
    int? IndirectionTableEntryCount,
    IReadOnlyList<string>? IndirectionProcessors);

public sealed record CimRssQueryResult(
    IReadOnlyList<RawCimRssRecord> Records,
    LiveRssDiagnosticCode? GlobalFailureCode,
    string? GlobalFailureReason,
    DateTimeOffset QueriedAtUtc,
    long ElapsedMs);

public static class NetworkDriverClassifier
{
    private static readonly string[] VirtualComponentPrefixes =
    [
        "WINTUN",
        "WIREGUARD",
        "TAP0901",
        "TAPWINDOWS",
        "OVPN",
        "ROOT\\",
        "SWD\\",
        "MS_NDISWAN",
        "MS_L2TP",
        "MS_PPTP",
        "MS_PPPOE",
        "MS_SSTPMINIPORT",
        "MS_AGILEVPN",
        "VMS_MP",
        "BTH\\MS_BTHPAN",
        "ZERO_TIER",
        "TAILSCALE"
    ];

    public static (bool IsVirtual, string? Reason) DetectVirtualAdapter(
        string instanceId,
        string? componentId,
        string? friendlyName)
    {
        var id = (instanceId ?? string.Empty).Trim().ToUpperInvariant();
        var comp = (componentId ?? string.Empty).Trim().ToUpperInvariant();
        var name = (friendlyName ?? string.Empty).Trim();

        if (!id.StartsWith("PCI\\", StringComparison.Ordinal) &&
            !id.StartsWith("USB\\", StringComparison.Ordinal))
        {
            return (true, $"Non-hardware PnP enumerator ({id.Split('\\').FirstOrDefault()})");
        }

        foreach (var prefix in VirtualComponentPrefixes)
        {
            if (comp.Contains(prefix, StringComparison.Ordinal) || id.StartsWith(prefix, StringComparison.Ordinal))
            {
                return (true, $"Virtual ComponentId/Enumerator match ({prefix})");
            }
        }

        if (name.Contains("WireGuard", StringComparison.OrdinalIgnoreCase) ||
            name.Contains("Wintun", StringComparison.OrdinalIgnoreCase) ||
            name.Contains("Hyper-V Virtual", StringComparison.OrdinalIgnoreCase) ||
            name.Contains("WAN Miniport", StringComparison.OrdinalIgnoreCase) ||
            name.Contains("Loopback", StringComparison.OrdinalIgnoreCase) ||
            name.Contains("VMware Virtual", StringComparison.OrdinalIgnoreCase) ||
            name.Contains("VirtualBox Host-Only", StringComparison.OrdinalIgnoreCase))
        {
            return (true, $"Virtual adapter signature in name ('{name}')");
        }

        return (false, null);
    }

    public static (NetworkDriverModel Model, string Evidence) ClassifyDriverModel(
        bool isVirtual,
        IReadOnlyList<string> importedDlls,
        string? ndisVersion = null,
        string? fileDescription = null)
    {
        if (isVirtual)
        {
            return (NetworkDriverModel.Virtual, "Virtual / Tunnel / Miniport adapter");
        }

        if (importedDlls.Any(d => d.Equals("netadaptercx.sys", StringComparison.OrdinalIgnoreCase)))
        {
            return (NetworkDriverModel.NetAdapterCx, "PE import table explicitly imports netadaptercx.sys");
        }

        // Some WDF class extensions are bound at runtime and absent from PE imports.
        if (fileDescription?.Contains("NetAdapterCx", StringComparison.OrdinalIgnoreCase) == true)
        {
            return (NetworkDriverModel.NetAdapterCx, "Driver FileDescription identifies NetAdapterCx");
        }

        if (importedDlls.Any(d => d.Equals("ndis.sys", StringComparison.OrdinalIgnoreCase)))
        {
            return (NetworkDriverModel.Ndis6, string.IsNullOrWhiteSpace(ndisVersion)
                ? "PE import table imports ndis.sys (NDIS 6.x)"
                : $"PE import table imports ndis.sys (NdisVersion={ndisVersion})");
        }

        if (!string.IsNullOrWhiteSpace(ndisVersion) && ndisVersion.StartsWith('6'))
        {
            return (NetworkDriverModel.Ndis6, $"Registry NdisVersion={ndisVersion}");
        }

        return (NetworkDriverModel.Unknown, "Driver binary imports unavailable or unrecognized");
    }

    public static string NormalizeGuid(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw)) return string.Empty;
        // Some providers prefix or suffix InstanceID with the store identifier.
        int first = raw.IndexOf('{');
        int last = raw.LastIndexOf('}');
        if (first >= 0 && last > first) raw = raw[first..(last + 1)];
        return Guid.TryParse(raw, out var guid) && guid != Guid.Empty
            ? guid.ToString("D").ToUpperInvariant() : string.Empty;
    }

    /// <summary>
    /// Matches a single network adapter to its CIM MSFT_NetAdapterRssSettingData record.
    /// Strict precedence: 1) InterfaceGuid == InstanceID, 2) exact unique NetConnectionID == Name.
    /// NEVER ambiguously matches two identical adapters by InterfaceDescription alone (T02).
    /// Prefers Source=2 (Operational) when multiple stores exist, falling back to Source=3 / unspecified with honest diagnostic code (T03).
    /// </summary>
    public static (RssState? LiveState, LiveRssDiagnostic Diagnostic) MatchLiveCimRss(
        string? interfaceGuid,
        string? netConnectionName,
        string? friendlyName,
        CimRssQueryResult query)
    {
        ArgumentNullException.ThrowIfNull(query);

        if (query.GlobalFailureCode.HasValue)
        {
            return (null, new LiveRssDiagnostic(
                query.GlobalFailureCode.Value,
                "MSFT_NetAdapterRssSettingData",
                null,
                query.GlobalFailureReason ?? query.GlobalFailureCode.Value.ToString(),
                query.QueriedAtUtc,
                query.ElapsedMs));
        }

        if (query.Records.Count == 0)
        {
            return (null, new LiveRssDiagnostic(
                LiveRssDiagnosticCode.EmptyResponse,
                "MSFT_NetAdapterRssSettingData",
                null,
                "CIM query succeeded but returned 0 RSS instances.",
                query.QueriedAtUtc,
                query.ElapsedMs));
        }

        string normGuid = NormalizeGuid(interfaceGuid);
        List<RawCimRssRecord> matched = [];
        string matchMethod = string.Empty;

        // 1. Primary identity: exact InterfaceGuid <-> CIM InstanceID (unambiguous even for identical dual NICs or renamed adapters)
        if (!string.IsNullOrEmpty(normGuid))
        {
            matched = query.Records
                .Where(r => NormalizeGuid(r.InstanceIdGuid) == normGuid)
                .ToList();
            if (matched.Count > 0) matchMethod = "InterfaceGuid";
        }

        // Descriptions are not unique, even when CIM happened to return only one NIC.
        // Never allow a name match to override contradictory interface GUIDs.
        if (matched.Count == 0 && !string.IsNullOrWhiteSpace(netConnectionName))
        {
            var byName = query.Records
                .Where(r => string.Equals(r.Name?.Trim(), netConnectionName.Trim(), StringComparison.OrdinalIgnoreCase))
                .ToList();
            var known = byName.Select(r => NormalizeGuid(r.InstanceIdGuid))
                .Where(g => g.Length > 0).Distinct().ToList();
            if (known.Count == 0 || (normGuid.Length == 0 && known.Count == 1))
            {
                matched = byName;
                matchMethod = "NetConnectionName";
            }
        }

        if (matched.Count == 0)
        {
            return (null, new LiveRssDiagnostic(
                LiveRssDiagnosticCode.AdapterNotMatched,
                "MSFT_NetAdapterRssSettingData",
                null,
                $"No matching CIM RSS instance found among {query.Records.Count} record(s) (Guid={(normGuid.Length > 0 ? "present" : "missing")}, Name={(string.IsNullOrWhiteSpace(netConnectionName) ? "missing" : "present")}).",
                query.QueriedAtUtc,
                query.ElapsedMs));
        }

        // Prefer Source=2 (Active/Operational), then Source=3 (System/Registry store), then any other
        var chosen = matched
            .OrderBy(r => r.Source switch { 2 => 0, 3 => 1, null => 2, _ => 3 })
            .First();

        if (matched.Count(r => r.Source == chosen.Source) != 1)
        {
            return (null, new LiveRssDiagnostic(LiveRssDiagnosticCode.AdapterNotMatched,
                "MSFT_NetAdapterRssSettingData", chosen.Source, "Ambiguous RSS records for this interface.",
                query.QueriedAtUtc, query.ElapsedMs));
        }

        var activeIndirCpus = chosen.IndirectionProcessors?
            .Select(s => s.Split(':'))
            .Where(parts => parts.Length == 2 && int.TryParse(parts[0], NumberStyles.Integer, CultureInfo.InvariantCulture, out int grp) && grp == 0 &&
                            int.TryParse(parts[1], NumberStyles.Integer, CultureInfo.InvariantCulture, out _))
            .Select(parts => int.Parse(parts[1], CultureInfo.InvariantCulture))
            .Distinct()
            .OrderBy(x => x)
            .ToArray();

        var state = new RssState(
            Enabled: chosen.Enabled,
            Profile: chosen.Profile,
            BaseProcessor: chosen.BaseProcessorNumber,
            MaxProcessor: chosen.MaxProcessorNumber,
            NumQueues: chosen.NumberOfReceiveQueues,
            MaxProcessors: chosen.MaxProcessors,
            ActiveIndirectionProcessors: activeIndirCpus is { Length: > 0 } ? activeIndirCpus : null,
            BaseProcessorGroup: chosen.BaseProcessorGroup,
            MaxProcessorGroup: chosen.MaxProcessorGroup,
            NumberOfInterruptMessages: chosen.NumberOfInterruptMessages,
            IndirectionTableEntryCount: chosen.IndirectionTableEntryCount,
            IndirectionProcessors: chosen.IndirectionProcessors,
            CimSource: chosen.Source);

        bool allCoreFieldsNull = !state.Enabled.HasValue && !state.Profile.HasValue &&
                                 !state.BaseProcessor.HasValue && !state.MaxProcessor.HasValue &&
                                 !state.NumQueues.HasValue && !state.MaxProcessors.HasValue;

        if (allCoreFieldsNull)
        {
            return (null, new LiveRssDiagnostic(
                LiveRssDiagnosticCode.MissingSource,
                $"MSFT_NetAdapterRssSettingData ({matchMethod})",
                chosen.Source,
                "Matched CIM RSS object has no populated RSS properties.",
                query.QueriedAtUtc,
                query.ElapsedMs));
        }

        LiveRssDiagnosticCode code = chosen.Source switch
        {
            2 => state.Enabled == false || (state.Enabled == true && state.NumQueues.HasValue &&
                state.Profile.HasValue && state.BaseProcessor.HasValue && state.MaxProcessor.HasValue &&
                state.MaxProcessors.HasValue && state.BaseProcessorGroup.HasValue && state.MaxProcessorGroup.HasValue)
                ? LiveRssDiagnosticCode.OkOperational
                : LiveRssDiagnosticCode.PartialData,
            3 => LiveRssDiagnosticCode.OkSystemOrRegistryStore,
            null => LiveRssDiagnosticCode.MissingSource,
            _ => LiveRssDiagnosticCode.OkUnspecifiedSource
        };

        string sourceDesc = chosen.Source switch
        {
            2 => $"MSFT_NetAdapterRssSettingData (Source=2 Operational, match={matchMethod})",
            3 => $"MSFT_NetAdapterRssSettingData (Source=3 System/Persistent store, match={matchMethod})",
            null => $"MSFT_NetAdapterRssSettingData (Source=missing, match={matchMethod})",
            int s => $"MSFT_NetAdapterRssSettingData (Source={s}, match={matchMethod})"
        };

        string? reason = code switch
        {
            LiveRssDiagnosticCode.OkOperational => null,
            LiveRssDiagnosticCode.OkSystemOrRegistryStore =>
                "CIM returned Source=3 (persistent/system store rather than Source=2 active operational store; link may be down or driver reports persistent state).",
            LiveRssDiagnosticCode.OkUnspecifiedSource =>
                "Unknown CIM source. Operational state not confirmed.",
            LiveRssDiagnosticCode.MissingSource =>
                "CIM returned RSS fields without a Source value; treat as unconfirmed operational state.",
            LiveRssDiagnosticCode.PartialData =>
                "CIM returned partial operational RSS fields (e.g. queue count unknown — never inferred from MSI-X vector count).",
            _ => null
        };

        return (state, new LiveRssDiagnostic(code, sourceDesc, chosen.Source, reason, query.QueriedAtUtc, query.ElapsedMs));
    }

    public static (bool HasDrift, IReadOnlyList<string> Details) DetectRssDrift(
        RssState registryRss,
        RssState? liveCimRss,
        bool isHybridCpu)
    {
        var details = new List<string>();

        bool hasBounds = registryRss.BaseProcessor.HasValue || registryRss.MaxProcessor.HasValue ||
                         registryRss.BaseProcessorGroup.HasValue || registryRss.MaxProcessorGroup.HasValue;
        if (registryRss.Enabled == true && hasBounds && registryRss.Profile == 6)
        {
            details.Add("*RSSProfile=6 (Balanced) does not support manual processor bounds.");
        }

        if (liveCimRss is null)
        {
            return (details.Count > 0, details);
        }

        if (registryRss.Enabled.HasValue && liveCimRss.Enabled.HasValue &&
            registryRss.Enabled.Value != liveCimRss.Enabled.Value)
        {
            details.Add($"RSS Enabled mismatch: Registry={registryRss.Enabled}, Live CIM={liveCimRss.Enabled}.");
        }

        if (registryRss.BaseProcessor.HasValue && liveCimRss.BaseProcessor.HasValue &&
            registryRss.BaseProcessor.Value != liveCimRss.BaseProcessor.Value)
        {
            details.Add($"RSS BaseProcessor drift: Registry={registryRss.BaseProcessor}, Live={liveCimRss.BaseProcessor}.");
        }

        if (registryRss.BaseProcessorGroup.HasValue && liveCimRss.BaseProcessorGroup.HasValue &&
            registryRss.BaseProcessorGroup.Value != liveCimRss.BaseProcessorGroup.Value)
        {
            details.Add($"RSS BaseProcessorGroup drift: Registry={registryRss.BaseProcessorGroup}, Live={liveCimRss.BaseProcessorGroup}.");
        }

        if (registryRss.MaxProcessor.HasValue && liveCimRss.MaxProcessor.HasValue &&
            registryRss.MaxProcessor.Value != liveCimRss.MaxProcessor.Value)
        {
            details.Add($"RSS MaxProcessor drift: Registry={registryRss.MaxProcessor}, Live={liveCimRss.MaxProcessor}.");
        }

        if (registryRss.MaxProcessorGroup.HasValue && liveCimRss.MaxProcessorGroup.HasValue &&
            registryRss.MaxProcessorGroup.Value != liveCimRss.MaxProcessorGroup.Value)
        {
            details.Add($"RSS MaxProcessorGroup drift: Registry={registryRss.MaxProcessorGroup}, Live={liveCimRss.MaxProcessorGroup}.");
        }

        if (registryRss.NumQueues.HasValue && liveCimRss.NumQueues.HasValue &&
            registryRss.NumQueues.Value != liveCimRss.NumQueues.Value)
        {
            details.Add($"RSS Queue count drift: Registry={registryRss.NumQueues}, Live={liveCimRss.NumQueues}.");
        }

        if (registryRss.MaxProcessors.HasValue && liveCimRss.MaxProcessors.HasValue &&
            registryRss.MaxProcessors.Value != liveCimRss.MaxProcessors.Value)
        {
            details.Add($"RSS MaxProcessors drift: Registry={registryRss.MaxProcessors}, Live={liveCimRss.MaxProcessors}.");
        }

        if (registryRss.Profile.HasValue && liveCimRss.Profile.HasValue &&
            registryRss.Profile.Value != liveCimRss.Profile.Value)
        {
            details.Add($"RSS Profile drift: Registry={registryRss.Profile}, Live={liveCimRss.Profile}.");
        }

        // Verify live IndirectionTable CPUs respect configured Group 0 bounds when present
        if (liveCimRss.ActiveIndirectionProcessors is { Count: > 0 } indirCpus &&
            (registryRss.BaseProcessor.HasValue || registryRss.MaxProcessor.HasValue))
        {
            int minBound = registryRss.BaseProcessor ?? 0;
            int maxBound = registryRss.MaxProcessor ?? int.MaxValue;
            var outside = indirCpus.Where(c => c < minBound || c > maxBound).ToArray();
            if (outside.Length > 0)
            {
                details.Add($"Live RSS IndirectionTable uses CPU(s) [{string.Join(", ", outside)}] outside Registry bounds [{minBound}..{(maxBound == int.MaxValue ? "max" : maxBound)}].");
            }
        }

        if (details.Count > 0 && isHybridCpu && registryRss.Profile is null && hasBounds)
        {
            details.Add("*RSSProfile is not explicit. Verify the effective profile before changing processor bounds.");
        }

        return (details.Count > 0, details);
    }
}

public sealed class WindowsNetworkDriverInspector : INetworkDriverInspector
{
    private readonly bool _isHybridCpu;
    private readonly IReadOnlyDictionary<string, WmiSignedDriverRecord>? _preloadedSignedDrivers;
    private readonly string? _wmiSignedError;

    public WindowsNetworkDriverInspector(
        bool isHybridCpu = false,
        IReadOnlyDictionary<string, WmiSignedDriverRecord>? preloadedSignedDrivers = null,
        string? wmiSignedError = null)
    {
        _isHybridCpu = isHybridCpu;
        _preloadedSignedDrivers = preloadedSignedDrivers;
        _wmiSignedError = wmiSignedError;
    }

    public IReadOnlyList<NetworkAdapterSnapshot> Inspect()
    {
        var list = new List<NetworkAdapterSnapshot>();
        var cimQuery = QueryLiveCimRssStates();
        var signedDrivers = _preloadedSignedDrivers ?? DeviceDriverInspector.ReadWmiSignedDriversSafe(out _);

        var adapters = new Dictionary<string, (string Name, string Connection, string Guid, string Service)>(
            StringComparer.OrdinalIgnoreCase);
        try
        {
            using var searcher = new ManagementObjectSearcher(
                "SELECT PNPDeviceID, Name, NetConnectionID, GUID, ServiceName FROM Win32_NetworkAdapter WHERE PNPDeviceID IS NOT NULL");
            searcher.Options.Timeout = TimeSpan.FromSeconds(5);
            using var results = searcher.Get();
            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    var id = obj["PNPDeviceID"]?.ToString();
                    if (string.IsNullOrWhiteSpace(id)) continue;
                    adapters[id] = (
                        obj["Name"]?.ToString() ?? id,
                        obj["NetConnectionID"]?.ToString() ?? string.Empty,
                        obj["GUID"]?.ToString() ?? string.Empty,
                        obj["ServiceName"]?.ToString() ?? string.Empty);
                }
            }
        }
        catch (Exception ex) when (ex is ManagementException or UnauthorizedAccessException or PlatformNotSupportedException or COMException)
        {
            // Recover physical NICs via present devnodes even without WMI.
        }

        foreach (var dev in NativeCfgMgrAndUsbApi.EnumeratePresentDevices("PCI"))
        {
            if (dev.Class.Equals("Net", StringComparison.OrdinalIgnoreCase))
                adapters.TryAdd(dev.Id, (dev.Name, string.Empty, string.Empty, dev.Service));
        }

        foreach (var (instanceId, adapter) in adapters)
        {
            var (friendlyName, netConnName, ifaceGuid, serviceName) = adapter;
            var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{instanceId}";
            var driverRel = WindowsRegistryStateStore.ReadHklmValue(enumBase, "Driver").StringValue;
            string? classKey = string.IsNullOrWhiteSpace(driverRel)
                ? null
                : $@"SYSTEM\CurrentControlSet\Control\Class\{driverRel}";

            // Recover InterfaceGuid directly from NetCfgInstanceId in Control\Class when Win32_NetworkAdapter omitted it!
            if (string.IsNullOrWhiteSpace(ifaceGuid) && classKey is not null)
            {
                ifaceGuid = WindowsRegistryStateStore.ReadHklmValue(classKey, "NetCfgInstanceId").StringValue ?? string.Empty;
            }

            string? componentId = classKey is null ? null : WindowsRegistryStateStore.ReadHklmValue(classKey, "ComponentId").StringValue;
            string? driverVer = classKey is null ? null : WindowsRegistryStateStore.ReadHklmValue(classKey, "DriverVersion").StringValue;
            string? ndisVer = classKey is null ? null : WindowsRegistryStateStore.ReadHklmValue(classKey, "NdisVersion").StringValue;

            var (isVirtual, virtualReason) = NetworkDriverClassifier.DetectVirtualAdapter(instanceId, componentId, friendlyName);

            string sysPath = DeviceDriverInspector.ResolveDriverSysPath(serviceName);
            var imports = isVirtual ? Array.Empty<string>() : PeImportInspector.ReadImportedDllNamesFromFile(sysPath);
            var description = isVirtual ? null : ReadFileDescription(sysPath);
            var (model, evidence) = NetworkDriverClassifier.ClassifyDriverModel(isVirtual, imports, ndisVer, description);

            var driverDetails = isVirtual
                ? null
                : DeviceDriverInspector.InspectDevice(instanceId, serviceName, signedDrivers, _wmiSignedError);

            var regRss = classKey is null ? new RssState(null, null, null, null, null, null) : ReadRegistryRss(classKey);
            var rssCaps = classKey is null || isVirtual ? null : ReadRssCapabilities(classKey);
            var (liveRss, liveDiag) = isVirtual
                ? (null, new LiveRssDiagnostic(LiveRssDiagnosticCode.AdapterNotMatched, "Virtual adapter", null, "Virtual adapter (RSS not applicable).", cimQuery.QueriedAtUtc, cimQuery.ElapsedMs))
                : NetworkDriverClassifier.MatchLiveCimRss(ifaceGuid, netConnName, friendlyName, cimQuery);

            var (hasDrift, driftDetails) = NetworkDriverClassifier.DetectRssDrift(regRss, liveRss?.CimSource == 2 ? liveRss : null, _isHybridCpu);

            var powerState = isVirtual ? PowerSavingSupportState.Unsupported : ReadPowerSavingState(instanceId);

            var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
            var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";
            var msiEnabled = WindowsRegistryStateStore.ReadHklmValue(msiKey, "MSISupported").DwordValue == 1;
            var msiLimitVal = WindowsRegistryStateStore.ReadHklmValue(msiKey, "MessageNumberLimit");
            var policyVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "DevicePolicy");
            var prioVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "DevicePriority");
            var maskVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "AssignmentSetOverride");

            var caps = isVirtual ? default : NativeCfgMgrAndUsbApi.ReadInterruptCapabilities(instanceId);
            list.Add(new NetworkAdapterSnapshot(
                instanceId.ToUpperInvariant(),
                ifaceGuid,
                friendlyName,
                string.IsNullOrWhiteSpace(sysPath) ? serviceName : Path.GetFileName(sysPath),
                driverVer ?? driverDetails?.PackageVersion ?? "Unknown",
                model,
                evidence,
                isVirtual,
                virtualReason,
                IsModdedDriverLikely: false,
                regRss,
                liveRss,
                hasDrift,
                driftDetails,
                powerState,
                caps.Capability,
                msiEnabled,
                msiLimitVal.Kind == StateValueKind.Dword ? (int)msiLimitVal.DwordValue!.Value : null,
                caps.Maximum,
                caps.SupportsIntx,
                AffinityGroup: 0,
                maskVal.TryAsAffinityMask(),
                policyVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPolicy), (int)policyVal.DwordValue!.Value)
                    ? (IrqPolicy)policyVal.DwordValue.Value
                    : IrqPolicy.MachineDefault,
                prioVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPriority), (int)prioVal.DwordValue!.Value)
                    ? (IrqPriority)prioVal.DwordValue.Value
                    : IrqPriority.Undefined,
                ClassRegistryPath: classKey,
                NetConnectionName: string.IsNullOrWhiteSpace(netConnName) ? null : netConnName,
                LiveRssDiagnostic: liveDiag,
                RssCapabilities: rssCaps,
                DriverDetails: driverDetails));
        }

        return list;
    }

    private static string? ReadFileDescription(string path)
    {
        if (!Path.IsPathFullyQualified(path) || !File.Exists(path)) return null;
        try
        {
            return FileVersionInfo.GetVersionInfo(path).FileDescription;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or
                                   System.ComponentModel.Win32Exception or ArgumentException or BadImageFormatException)
        {
            return null;
        }
    }

    private static RssState ReadRegistryRss(string classKey)
    {
        int? ReadInt(string name)
        {
            var v = WindowsRegistryStateStore.ReadHklmValue(classKey, name);
            if (v.Kind == StateValueKind.Dword && v.DwordValue.HasValue) return (int)v.DwordValue.Value;
            if (v.Kind == StateValueKind.Text && int.TryParse(v.StringValue, NumberStyles.Integer, CultureInfo.InvariantCulture, out int parsed)) return parsed;
            return null;
        }

        int? enabledInt = ReadInt("*RSS");
        return new RssState(
            Enabled: enabledInt.HasValue ? enabledInt.Value != 0 : null,
            Profile: ReadInt("*RSSProfile"),
            BaseProcessor: ReadInt("*RssBaseProcNumber"),
            MaxProcessor: ReadInt("*RssMaxProcNumber"),
            NumQueues: ReadInt("*NumRssQueues"),
            MaxProcessors: ReadInt("*MaxRssProcessors"),
            BaseProcessorGroup: ReadInt("*RssBaseProcGroup"),
            MaxProcessorGroup: ReadInt("*RssMaxProcGroup"));
    }

    private static RssCapabilities? ReadRssCapabilities(string classKey)
    {
        try
        {
            using var ndiParams = Microsoft.Win32.Registry.LocalMachine.OpenSubKey($@"{classKey}\Ndi\params", writable: false);
            if (ndiParams is null) return null;

            bool HasParam(string name)
            {
                using var k = ndiParams.OpenSubKey(name, writable: false);
                return k is not null;
            }

            static IReadOnlyList<int>? ReadEnumValues(Microsoft.Win32.RegistryKey parent, string paramName)
            {
                using var enumKey = parent.OpenSubKey($@"{paramName}\Enum", writable: false);
                if (enumKey is null) return null;
                var vals = new List<int>();
                foreach (var name in enumKey.GetValueNames())
                {
                    if (int.TryParse(name.Trim(), NumberStyles.Integer, CultureInfo.InvariantCulture, out int v))
                        vals.Add(v);
                }
                vals.Sort();
                return vals.Count > 0 ? vals.Distinct().ToArray() : null;
            }

            static (int? Min, int? Max) ReadIntRange(Microsoft.Win32.RegistryKey parent, string paramName)
            {
                using var k = parent.OpenSubKey(paramName, writable: false);
                if (k is null) return (null, null);
                int? Parse(object? o) => o is not null && int.TryParse(o.ToString()?.Trim(), NumberStyles.Integer, CultureInfo.InvariantCulture, out int v) ? v : null;
                return (Parse(k.GetValue("Min")), Parse(k.GetValue("Max")));
            }

            var queueEnum = ReadEnumValues(ndiParams, "*NumRssQueues");
            var (minQ, maxQ) = ReadIntRange(ndiParams, "*NumRssQueues");
            var profileEnum = ReadEnumValues(ndiParams, "*RSSProfile");

            bool supBase = HasParam("*RssBaseProcNumber");
            bool supMax = HasParam("*RssMaxProcNumber");
            bool supMaxProcs = HasParam("*MaxRssProcessors");
            bool supQueues = HasParam("*NumRssQueues");
            bool supProfile = HasParam("*RSSProfile");

            var evParts = new List<string>();
            if (queueEnum is { Count: > 0 })
                evParts.Add($"*NumRssQueues Enum={{{string.Join(",", queueEnum)}}}");
            else if (minQ.HasValue || maxQ.HasValue)
                evParts.Add($"*NumRssQueues Range=[{minQ?.ToString(CultureInfo.InvariantCulture) ?? "?"}..{maxQ?.ToString(CultureInfo.InvariantCulture) ?? "?"}]");
            if (profileEnum is { Count: > 0 })
                evParts.Add($"*RSSProfile Enum={{{string.Join(",", profileEnum)}}}");

            return new RssCapabilities(
                SupportedQueueValues: queueEnum,
                MinQueues: minQ,
                MaxQueues: maxQ,
                SupportedProfiles: profileEnum,
                SupportsBaseProc: supBase,
                SupportsMaxProc: supMax,
                SupportsMaxProcessors: supMaxProcs,
                SupportsQueueCount: supQueues,
                SupportsProfile: supProfile,
                Evidence: evParts.Count > 0 ? string.Join("; ", evParts) : "Ndi\\params present (no explicit enum bounds)");
        }
        catch
        {
            return null;
        }
    }

    private static CimRssQueryResult QueryLiveCimRssStates()
    {
        var sw = Stopwatch.StartNew();
        var queriedAt = DateTimeOffset.UtcNow;
        var records = new List<RawCimRssRecord>();
        try
        {
            using var searcher = new ManagementObjectSearcher(
                @"root\StandardCimv2",
                "SELECT * FROM MSFT_NetAdapterRssSettingData");
            searcher.Options.Timeout = TimeSpan.FromSeconds(5);
            using var results = searcher.Get();

            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    // WMI property sets vary by OS build and network provider.
                    // Reading a missing indexer can throw and invalidate every other adapter.
                    var fields = obj.Properties.Cast<PropertyData>()
                        .ToDictionary(p => p.Name, StringComparer.OrdinalIgnoreCase);
                    object? Field(string key)
                    {
                        try { return fields.GetValueOrDefault(key)?.Value; }
                        catch (Exception ex) when (ex is ManagementException or COMException) { return null; }
                    }
                    var indirList = ExtractIndirectionProcessors(Field("IndirectionTable"));
                    records.Add(new RawCimRssRecord(
                        InstanceIdGuid: Field("InterfaceGuid")?.ToString() ?? Field("InstanceID")?.ToString(),
                        Name: Field("Name")?.ToString(),
                        InterfaceDescription: Field("InterfaceDescription")?.ToString(),
                        Source: TryToInt(Field("Source")),
                        Enabled: Field("Enabled") is bool b ? b : null,
                        Profile: TryToInt(Field("Profile")),
                        BaseProcessorNumber: TryToInt(Field("BaseProcessorNumber")),
                        BaseProcessorGroup: TryToInt(Field("BaseProcessorGroup")),
                        MaxProcessorNumber: TryToInt(Field("MaxProcessorNumber")),
                        MaxProcessorGroup: TryToInt(Field("MaxProcessorGroup")),
                        NumberOfReceiveQueues: TryToInt(Field("NumberOfReceiveQueues")),
                        MaxProcessors: TryToInt(Field("MaxProcessors")),
                        NumberOfInterruptMessages: TryToInt(Field("NumberOfInterruptMessages")),
                        IndirectionTableEntryCount: TryToInt(Field("IndirectionTableEntryCount")),
                        IndirectionProcessors: indirList));
                }
            }

            sw.Stop();
            return new CimRssQueryResult(records, null, null, queriedAt, sw.ElapsedMilliseconds);
        }
        catch (ManagementException mex)
        {
            sw.Stop();
            LiveRssDiagnosticCode code = mex.ErrorCode switch
            {
                ManagementStatus.AccessDenied => LiveRssDiagnosticCode.AccessDenied,
                ManagementStatus.Timedout => LiveRssDiagnosticCode.Timeout,
                _ => LiveRssDiagnosticCode.CimUnavailable
            };
            return new CimRssQueryResult(records, code, $"CIM {mex.ErrorCode}: {mex.Message}", queriedAt, sw.ElapsedMilliseconds);
        }
        catch (UnauthorizedAccessException uex)
        {
            sw.Stop();
            return new CimRssQueryResult(records, LiveRssDiagnosticCode.AccessDenied, $"Access denied: {uex.Message}", queriedAt, sw.ElapsedMilliseconds);
        }
        catch (TimeoutException tex)
        {
            sw.Stop();
            return new CimRssQueryResult(records, LiveRssDiagnosticCode.Timeout, $"CIM query timed out: {tex.Message}", queriedAt, sw.ElapsedMilliseconds);
        }
        catch (Exception ex) when (ex is PlatformNotSupportedException or COMException or InvalidOperationException)
        {
            sw.Stop();
            return new CimRssQueryResult(records, LiveRssDiagnosticCode.CimUnavailable, $"{ex.GetType().Name}: {ex.Message}", queriedAt, sw.ElapsedMilliseconds);
        }
    }

    private static List<string>? ExtractIndirectionProcessors(object? raw)
    {
        if (raw is not ManagementBaseObject[] arr || arr.Length == 0) return null;
        var seen = new HashSet<string>(StringComparer.Ordinal);
        var list = new List<string>();
        foreach (var entry in arr)
        {
            if (entry is null) continue;
            try
            {
                int? grp = TryToInt(entry["Group"]);
                int? num = TryToInt(entry["Number"]);
                if (grp.HasValue && num.HasValue)
                {
                    string key = $"{grp.Value}:{num.Value}";
                    if (seen.Add(key)) list.Add(key);
                }
            }
            catch
            {
                // Ignore malformed embedded CIM processor entry
            }
            finally
            {
                entry.Dispose();
            }
        }
        return list.Count > 0 ? list : null;
    }

    private static int? TryToInt(object? raw)
    {
        if (raw is null) return null;
        try
        {
            return Convert.ToInt32(raw, CultureInfo.InvariantCulture);
        }
        catch
        {
            return null;
        }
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
