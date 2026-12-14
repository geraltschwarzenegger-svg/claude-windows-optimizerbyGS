using System.Globalization;
using System.Management;
using Exovance.Core;
using Exovance.Windows;

namespace Exovance.Diagnostics.Network;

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
        string? ndisVersion = null)
    {
        if (isVirtual)
        {
            return (NetworkDriverModel.Virtual, "Virtual / Tunnel / Miniport adapter");
        }

        if (importedDlls.Any(d => d.Equals("netadaptercx.sys", StringComparison.OrdinalIgnoreCase)))
        {
            return (NetworkDriverModel.NetAdapterCx, "PE import table explicitly imports netadaptercx.sys");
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

    public static (bool HasDrift, IReadOnlyList<string> Details) DetectRssDrift(
        RssState registryRss,
        RssState? liveCimRss,
        bool isHybridCpu)
    {
        var details = new List<string>();

        if (isHybridCpu && registryRss.Enabled == true && registryRss.Profile != 4)
        {
            details.Add(
                $"Hybrid CPU with *RSSProfile={registryRss.Profile?.ToString(CultureInfo.InvariantCulture) ?? "<Absent>"} (expected 4=ClosestProcessorStatic so Windows 11 NDIS honors Base/Max bounds).");
        }

        if (liveCimRss is null)
        {
            return (details.Count > 0, details);
        }

        if (registryRss.Enabled.HasValue && liveCimRss.Enabled.HasValue &&
            registryRss.Enabled.Value != liveCimRss.Enabled.Value)
        {
            details.Add($"RSS Enabled mismatch: Registry={registryRss.Enabled}, Live CIM(Source=2)={liveCimRss.Enabled}.");
        }

        if (registryRss.BaseProcessor.HasValue && liveCimRss.BaseProcessor.HasValue &&
            registryRss.BaseProcessor.Value != liveCimRss.BaseProcessor.Value)
        {
            details.Add($"RSS BaseProcessor drift: Registry={registryRss.BaseProcessor}, Live NDIS={liveCimRss.BaseProcessor}.");
        }

        if (registryRss.MaxProcessor.HasValue && liveCimRss.MaxProcessor.HasValue &&
            registryRss.MaxProcessor.Value != liveCimRss.MaxProcessor.Value)
        {
            details.Add($"RSS MaxProcessor drift: Registry={registryRss.MaxProcessor}, Live NDIS={liveCimRss.MaxProcessor}.");
        }

        if (registryRss.NumQueues.HasValue && liveCimRss.NumQueues.HasValue &&
            registryRss.NumQueues.Value != liveCimRss.NumQueues.Value)
        {
            details.Add($"RSS Queue count drift: Registry={registryRss.NumQueues}, Live NDIS={liveCimRss.NumQueues}.");
        }

        if (registryRss.Profile.HasValue && liveCimRss.Profile.HasValue &&
            registryRss.Profile.Value != liveCimRss.Profile.Value)
        {
            details.Add($"RSS Profile drift: Registry={registryRss.Profile}, Live NDIS={liveCimRss.Profile}.");
        }

        return (details.Count > 0, details);
    }
}

public sealed class WindowsNetworkDriverInspector : INetworkDriverInspector
{
    private readonly bool _isHybridCpu;

    public WindowsNetworkDriverInspector(bool isHybridCpu = false)
    {
        _isHybridCpu = isHybridCpu;
    }

    public IReadOnlyList<NetworkAdapterSnapshot> Inspect()
    {
        var list = new List<NetworkAdapterSnapshot>();
        var liveRssByName = ReadLiveCimRssStates();

        try
        {
            using var searcher = new ManagementObjectSearcher(
                "SELECT PNPDeviceID, Name, NetConnectionID, GUID, ServiceName, PhysicalAdapter FROM Win32_NetworkAdapter WHERE PNPDeviceID IS NOT NULL");
            using var results = searcher.Get();

            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    var instanceId = obj["PNPDeviceID"]?.ToString();
                    if (string.IsNullOrWhiteSpace(instanceId))
                    {
                        continue;
                    }

                    var friendlyName = obj["Name"]?.ToString() ?? instanceId;
                    var netConnName = obj["NetConnectionID"]?.ToString() ?? string.Empty;
                    var ifaceGuid = obj["GUID"]?.ToString() ?? string.Empty;
                    var serviceName = obj["ServiceName"]?.ToString() ?? string.Empty;

                    var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{instanceId}";
                    var driverRel = WindowsRegistryStateStore.ReadHklmValue(enumBase, "Driver").StringValue;
                    string? classKey = string.IsNullOrWhiteSpace(driverRel)
                        ? null
                        : $@"SYSTEM\CurrentControlSet\Control\Class\{driverRel}";

                    string? componentId = classKey is null ? null : WindowsRegistryStateStore.ReadHklmValue(classKey, "ComponentId").StringValue;
                    string? driverVer = classKey is null ? null : WindowsRegistryStateStore.ReadHklmValue(classKey, "DriverVersion").StringValue;
                    string? ndisVer = classKey is null ? null : WindowsRegistryStateStore.ReadHklmValue(classKey, "NdisVersion").StringValue;

                    var (isVirtual, virtualReason) = NetworkDriverClassifier.DetectVirtualAdapter(instanceId, componentId, friendlyName);

                    string sysPath = ResolveDriverSysPath(serviceName);
                    var imports = isVirtual ? Array.Empty<string>() : PeImportInspector.ReadImportedDllNamesFromFile(sysPath);
                    var (model, evidence) = NetworkDriverClassifier.ClassifyDriverModel(isVirtual, imports, ndisVer);

                    var regRss = classKey is null ? new RssState(null, null, null, null, null, null) : ReadRegistryRss(classKey);
                    liveRssByName.TryGetValue(netConnName, out var liveRss);

                    var (hasDrift, driftDetails) = NetworkDriverClassifier.DetectRssDrift(regRss, liveRss, _isHybridCpu);

                    var powerState = ReadPowerSavingState(instanceId);
                    bool isModdedLikely = model == NetworkDriverModel.NetAdapterCx &&
                                          friendlyName.Contains("Realtek", StringComparison.OrdinalIgnoreCase) &&
                                          powerState == PowerSavingSupportState.Unsupported;

                    var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
                    var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";
                    var msiEnabled = WindowsRegistryStateStore.ReadHklmValue(msiKey, "MSISupported").DwordValue == 1;
                    var msiLimitVal = WindowsRegistryStateStore.ReadHklmValue(msiKey, "MessageNumberLimit");
                    var policyVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "DevicePolicy");
                    var prioVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "DevicePriority");
                    var maskVal = WindowsRegistryStateStore.ReadHklmValue(affKey, "AssignmentSetOverride");

                    list.Add(new NetworkAdapterSnapshot(
                        instanceId.ToUpperInvariant(),
                        ifaceGuid,
                        friendlyName,
                        string.IsNullOrWhiteSpace(sysPath) ? serviceName : Path.GetFileName(sysPath),
                        driverVer ?? "Unknown",
                        model,
                        evidence,
                        isVirtual,
                        virtualReason,
                        isModdedLikely,
                        regRss,
                        liveRss,
                        hasDrift,
                        driftDetails,
                        powerState,
                        isVirtual ? MsiCapability.None : MsiCapability.MsiX,
                        msiEnabled,
                        msiLimitVal.Kind == StateValueKind.Dword ? (int)msiLimitVal.DwordValue!.Value : null,
                        null,
                        SupportsIntx: true,
                        AffinityGroup: 0,
                        maskVal.TryAsAffinityMask(),
                        policyVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPolicy), (int)policyVal.DwordValue!.Value)
                            ? (IrqPolicy)policyVal.DwordValue.Value
                            : IrqPolicy.MachineDefault,
                        prioVal.Kind == StateValueKind.Dword && Enum.IsDefined(typeof(IrqPriority), (int)prioVal.DwordValue!.Value)
                            ? (IrqPriority)prioVal.DwordValue.Value
                            : IrqPriority.Undefined,
                        ClassRegistryPath: classKey));
                }
            }
        }
        catch
        {
            // Graceful empty/partial result if WMI restricted
        }

        return list;
    }

    private static string ResolveDriverSysPath(string serviceName)
    {
        if (string.IsNullOrWhiteSpace(serviceName))
        {
            return string.Empty;
        }

        var imgPath = WindowsRegistryStateStore.ReadHklmValue($@"SYSTEM\CurrentControlSet\Services\{serviceName}", "ImagePath").StringValue;
        if (string.IsNullOrWhiteSpace(imgPath))
        {
            return string.Empty;
        }

        var cleaned = imgPath.Trim().Trim('"');
        if (cleaned.StartsWith(@"\SystemRoot\", StringComparison.OrdinalIgnoreCase))
        {
            var winDir = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
            return Path.Combine(winDir, cleaned[@"\SystemRoot\".Length..]);
        }

        if (cleaned.StartsWith(@"system32\", StringComparison.OrdinalIgnoreCase))
        {
            var winDir = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
            return Path.Combine(winDir, cleaned);
        }

        return cleaned;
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
            enabledInt.HasValue ? enabledInt.Value != 0 : null,
            ReadInt("*RSSProfile"),
            ReadInt("*RssBaseProcNumber"),
            ReadInt("*RssMaxProcNumber"),
            ReadInt("*NumRssQueues"),
            ReadInt("*MaxRssProcessors"));
    }

    private static Dictionary<string, RssState> ReadLiveCimRssStates()
    {
        var map = new Dictionary<string, RssState>(StringComparer.OrdinalIgnoreCase);
        try
        {
            using var searcher = new ManagementObjectSearcher(
                @"root\StandardCimv2",
                "SELECT Name, Enabled, Profile, BaseProcessorNumber, MaxProcessorNumber, NumberOfReceiveQueues, MaxProcessors FROM MSFT_NetAdapterRssSettingData WHERE Source = 2");
            using var results = searcher.Get();

            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    var name = obj["Name"]?.ToString();
                    if (string.IsNullOrWhiteSpace(name))
                    {
                        continue;
                    }

                    bool? enabled = obj["Enabled"] is bool b ? b : null;
                    int? profile = TryToInt(obj["Profile"]);
                    int? baseProc = TryToInt(obj["BaseProcessorNumber"]);
                    int? maxProc = TryToInt(obj["MaxProcessorNumber"]);
                    int? queues = TryToInt(obj["NumberOfReceiveQueues"]);
                    int? maxProcs = TryToInt(obj["MaxProcessors"]);

                    map[name] = new RssState(enabled, profile, baseProc, maxProc, queues, maxProcs);
                }
            }
        }
        catch
        {
            // StandardCimv2 may be restricted in non-elevated/sandboxed environments
        }

        return map;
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
