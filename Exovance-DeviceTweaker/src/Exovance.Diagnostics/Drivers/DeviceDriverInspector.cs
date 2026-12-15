using System.Diagnostics;
using System.Management;
using Exovance.Core;
using Exovance.Windows;

namespace Exovance.Diagnostics.Drivers;

public sealed record WmiSignedDriverRecord(
    string DeviceId,
    string? DeviceName,
    string? ProviderName,
    string? InfName,
    string? DriverVersion,
    DateTimeOffset? DriverDate,
    bool? IsSigned,
    string? Signer);

/// <summary>
/// Pure user-mode Driver Awareness inspector combining CfgMgr32 DEVPKEY_Device_Driver*,
/// Services ImagePath -> SYS FileVersionInfo, WinVerifyTrust (Embedded + Catalog),
/// and optional Win32_PnPSignedDriver supplement. Zero guesswork on modded drivers.
/// </summary>
public static class DeviceDriverInspector
{
    public static Dictionary<string, WmiSignedDriverRecord> ReadWmiSignedDriversSafe(out string? wmiError)
    {
        wmiError = null;
        var map = new Dictionary<string, WmiSignedDriverRecord>(StringComparer.OrdinalIgnoreCase);
        try
        {
            using var searcher = new ManagementObjectSearcher(
                @"root\cimv2",
                "SELECT DeviceID, DeviceName, DriverProviderName, InfName, DriverVersion, DriverDate, IsSigned, Signer FROM Win32_PnPSignedDriver WHERE DeviceID IS NOT NULL");
            searcher.Options.Timeout = TimeSpan.FromSeconds(5);
            using var results = searcher.Get();
            foreach (ManagementObject obj in results)
            {
                using (obj)
                {
                    var id = obj["DeviceID"]?.ToString();
                    if (string.IsNullOrWhiteSpace(id)) continue;

                    DateTimeOffset? parsedDate = null;
                    var rawDate = obj["DriverDate"]?.ToString();
                    if (!string.IsNullOrWhiteSpace(rawDate))
                    {
                        try
                        {
                            var dt = ManagementDateTimeConverter.ToDateTime(rawDate);
                            parsedDate = new DateTimeOffset(dt.ToUniversalTime(), TimeSpan.Zero);
                        }
                        catch
                        {
                            // Ignore malformed WMI date strings
                        }
                    }

                    map[id] = new WmiSignedDriverRecord(
                        id,
                        obj["DeviceName"]?.ToString(),
                        obj["DriverProviderName"]?.ToString(),
                        obj["InfName"]?.ToString(),
                        obj["DriverVersion"]?.ToString(),
                        parsedDate,
                        obj["IsSigned"] is bool b ? b : null,
                        obj["Signer"]?.ToString());
                }
            }
        }
        catch (Exception ex)
        {
            wmiError = $"{ex.GetType().Name}: {ex.Message}";
        }

        return map;
    }

    public static DeviceDriverDetails InspectDevice(
        string instanceId,
        string? fallbackServiceName = null,
        IReadOnlyDictionary<string, WmiSignedDriverRecord>? wmiSignedDrivers = null,
        string? wmiUnavailableReason = null)
    {
        if (string.IsNullOrWhiteSpace(instanceId))
        {
            return new DeviceDriverDetails(
                fallbackServiceName, null, null, null, null, null, null, null,
                DriverSignatureStatus.Unavailable, null, "No device instance ID");
        }

        string? service = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(instanceId, in NativeCfgMgrAndUsbApi.DevPkeyService);
        if (string.IsNullOrWhiteSpace(service)) service = fallbackServiceName;

        string? infName = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(instanceId, in NativeCfgMgrAndUsbApi.DevPkeyDriverInfPath);
        string? infSection = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(instanceId, in NativeCfgMgrAndUsbApi.DevPkeyDriverInfSection);
        string? provider = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(instanceId, in NativeCfgMgrAndUsbApi.DevPkeyDriverProvider);
        string? pkgVer = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(instanceId, in NativeCfgMgrAndUsbApi.DevPkeyDriverVersion);
        DateTimeOffset? drvDate = NativeCfgMgrAndUsbApi.TryGetDevNodeFileTimeProperty(instanceId, in NativeCfgMgrAndUsbApi.DevPkeyDriverDate);

        // Fallback to Control\Class registry when DEVPKEY is absent
        string? driverRel = WindowsRegistryStateStore.ReadHklmValue($@"SYSTEM\CurrentControlSet\Enum\{instanceId}", "Driver").StringValue;
        if (!string.IsNullOrWhiteSpace(driverRel))
        {
            string classKey = $@"SYSTEM\CurrentControlSet\Control\Class\{driverRel}";
            infName ??= WindowsRegistryStateStore.ReadHklmValue(classKey, "InfPath").StringValue;
            infSection ??= WindowsRegistryStateStore.ReadHklmValue(classKey, "InfSection").StringValue;
            provider ??= WindowsRegistryStateStore.ReadHklmValue(classKey, "ProviderName").StringValue;
            pkgVer ??= WindowsRegistryStateStore.ReadHklmValue(classKey, "DriverVersion").StringValue;
        }

        WmiSignedDriverRecord? wmi = null;
        wmiSignedDrivers?.TryGetValue(instanceId, out wmi);

        string sysPath = ResolveDriverSysPath(service);
        string? sysFileName = string.IsNullOrWhiteSpace(sysPath) ? null : Path.GetFileName(sysPath);
        string? sysFileVer = TryReadSysFileVersion(sysPath);
        DriverSignatureVerification? sig = string.IsNullOrWhiteSpace(sysPath)
            ? null
            : NativeDriverSignatureApi.VerifyFile(sysPath);

        return BuildDetails(
            service,
            sysFileName,
            sysFileVer,
            pkgVer,
            infName,
            infSection,
            provider,
            drvDate,
            sig,
            wmi,
            wmiUnavailableReason);
    }

    /// <summary>
    /// Pure deterministic composer (unit-testable for T07: package vs SYS mismatch, catalog-only signature, missing SYS or WMI).
    /// </summary>
    public static DeviceDriverDetails BuildDetails(
        string? serviceName,
        string? sysFileName,
        string? sysFileVersion,
        string? packageVersion,
        string? infName,
        string? infSection,
        string? provider,
        DateTimeOffset? driverDate,
        DriverSignatureVerification? winVerifyTrust,
        WmiSignedDriverRecord? wmiRecord,
        string? wmiUnavailableReason = null)
    {
        string? finalInf = !string.IsNullOrWhiteSpace(infName) ? infName : wmiRecord?.InfName;
        string? finalProvider = !string.IsNullOrWhiteSpace(provider) ? provider : wmiRecord?.ProviderName;
        string? finalPkgVer = !string.IsNullOrWhiteSpace(packageVersion) ? packageVersion : wmiRecord?.DriverVersion;
        DateTimeOffset? finalDate = driverDate ?? wmiRecord?.DriverDate;

        var notes = new List<string>();
        DriverSignatureStatus status;
        string? signer;
        string source;

        if (winVerifyTrust is not null && winVerifyTrust.Status is DriverSignatureStatus.ValidEmbedded or DriverSignatureStatus.ValidCatalog)
        {
            status = winVerifyTrust.Status;
            signer = !string.IsNullOrWhiteSpace(winVerifyTrust.SignerName) ? winVerifyTrust.SignerName : wmiRecord?.Signer;
            source = winVerifyTrust.Source;
            if (status == DriverSignatureStatus.ValidCatalog)
            {
                notes.Add("Signed via Windows Driver Catalog (.cat); embedded PE Authenticode absent (normal for WHQL/inbox drivers).");
            }
        }
        else if (winVerifyTrust is { Status: DriverSignatureStatus.FileMissing })
        {
            if (wmiRecord?.IsSigned == true)
            {
                status = DriverSignatureStatus.PnpReportedSigned;
                signer = wmiRecord.Signer;
                source = "Win32_PnPSignedDriver (SYS binary missing on disk; PnP metadata only)";
                notes.Add("SYS binary could not be inspected on disk; signature reflects PnP store record only.");
            }
            else
            {
                status = DriverSignatureStatus.FileMissing;
                signer = wmiRecord?.Signer;
                source = winVerifyTrust.Source;
                notes.Add("Driver SYS file not found on disk; binary version and Authenticode check skipped.");
            }
        }
        else if (winVerifyTrust is not null)
        {
            status = winVerifyTrust.Status;
            signer = winVerifyTrust.SignerName ?? wmiRecord?.Signer;
            source = winVerifyTrust.Source;
        }
        else if (wmiRecord is not null)
        {
            status = wmiRecord.IsSigned switch
            {
                true => DriverSignatureStatus.PnpReportedSigned,
                false => DriverSignatureStatus.NotSigned,
                null => DriverSignatureStatus.Unknown
            };
            signer = wmiRecord.Signer;
            source = "Win32_PnPSignedDriver (no SYS ImagePath resolved)";
            notes.Add("Service ImagePath unavailable; signature reflects Win32_PnPSignedDriver metadata only.");
        }
        else
        {
            status = string.IsNullOrWhiteSpace(sysFileName) ? DriverSignatureStatus.FileMissing : DriverSignatureStatus.Unavailable;
            signer = null;
            source = !string.IsNullOrWhiteSpace(wmiUnavailableReason)
                ? $"Unavailable (no SYS check; WMI error: {wmiUnavailableReason})"
                : "Unavailable (no SYS path and no Win32_PnPSignedDriver record)";
            notes.Add("Neither local SYS verification nor Win32_PnPSignedDriver data was available.");
        }

        if (!string.IsNullOrWhiteSpace(finalPkgVer) && !string.IsNullOrWhiteSpace(sysFileVersion) &&
            !DeviceDriverDetails.NormalizeVersion(finalPkgVer).Equals(DeviceDriverDetails.NormalizeVersion(sysFileVersion), StringComparison.OrdinalIgnoreCase))
        {
            notes.Add($"INF package version ({finalPkgVer}) differs from SYS binary FileVersion ({sysFileVersion}).");
        }

        if (!string.IsNullOrWhiteSpace(wmiUnavailableReason) && wmiRecord is null && winVerifyTrust is not null)
        {
            notes.Add($"Win32_PnPSignedDriver unavailable ({wmiUnavailableReason}); verified via local WinVerifyTrust only.");
        }

        return new DeviceDriverDetails(
            ServiceName: string.IsNullOrWhiteSpace(serviceName) ? null : serviceName.Trim(),
            SysFileName: string.IsNullOrWhiteSpace(sysFileName) ? null : sysFileName.Trim(),
            SysFileVersion: string.IsNullOrWhiteSpace(sysFileVersion) ? null : sysFileVersion.Trim(),
            PackageVersion: string.IsNullOrWhiteSpace(finalPkgVer) ? null : finalPkgVer.Trim(),
            InfName: string.IsNullOrWhiteSpace(finalInf) ? null : Path.GetFileName(finalInf.Trim()),
            InfSection: string.IsNullOrWhiteSpace(infSection) ? null : infSection.Trim(),
            Provider: string.IsNullOrWhiteSpace(finalProvider) ? null : finalProvider.Trim(),
            DriverDate: finalDate,
            SignatureStatus: status,
            SignerName: string.IsNullOrWhiteSpace(signer) ? null : signer.Trim(),
            SignatureSource: source,
            DiagnosticNote: notes.Count > 0 ? string.Join(" ", notes) : null);
    }

    public static string ResolveDriverSysPath(string? serviceName)
    {
        if (string.IsNullOrWhiteSpace(serviceName)) return string.Empty;

        var imgPath = WindowsRegistryStateStore.ReadHklmValue($@"SYSTEM\CurrentControlSet\Services\{serviceName}", "ImagePath").StringValue;
        if (string.IsNullOrWhiteSpace(imgPath)) return string.Empty;

        var cleaned = Environment.ExpandEnvironmentVariables(imgPath.Trim()).Trim('"');
        if (cleaned.StartsWith(@"\??\", StringComparison.Ordinal)) cleaned = cleaned[4..];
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

    private static string? TryReadSysFileVersion(string sysPath)
    {
        if (!Path.IsPathFullyQualified(sysPath) || !File.Exists(sysPath)) return null;
        try
        {
            var info = FileVersionInfo.GetVersionInfo(sysPath);
            if (!string.IsNullOrWhiteSpace(info.FileVersion)) return info.FileVersion.Trim();
            if (!string.IsNullOrWhiteSpace(info.ProductVersion)) return info.ProductVersion.Trim();
            return null;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or
                                   System.ComponentModel.Win32Exception or ArgumentException or BadImageFormatException)
        {
            return null;
        }
    }
}
