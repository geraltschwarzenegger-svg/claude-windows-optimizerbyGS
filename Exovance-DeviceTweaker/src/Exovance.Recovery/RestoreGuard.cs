using Exovance.Core;
using System.Globalization;

namespace Exovance.Recovery;

// Validate imported values as well as their paths before opening the restore preview.
public static class RestoreGuard
{
    public static void Check(ExecutionPlan plan, IReadOnlyList<PciDeviceSnapshot> devices, int cpuCount)
    {
        ArgumentNullException.ThrowIfNull(plan);
        ArgumentNullException.ThrowIfNull(devices);
        foreach (var group in plan.Entries.GroupBy(e => e.Target.DeviceInstanceId, StringComparer.OrdinalIgnoreCase))
        {
            var device = devices.FirstOrDefault(d => d.InstanceId.Equals(group.Key, StringComparison.OrdinalIgnoreCase));
            if (device is null || device.AffinityGroup != 0 || device.GpuClass == GpuClass.Virtual ||
                device.NetworkDetails is { IsVirtual: true } or { DriverModel: NetworkDriverModel.Virtual })
                throw new InvalidDataException("Restore device is missing or read-only.");
            foreach (var e in group.Where(e => e.RequiresWrite))
            {
                var value = e.Proposed;
                if (value.Kind == StateValueKind.Absent) continue;
                uint? n = value.Kind == StateValueKind.Dword ? value.DwordValue :
                    value.Kind == StateValueKind.Text && uint.TryParse(value.StringValue, NumberStyles.None,
                        CultureInfo.InvariantCulture, out uint raw) ? raw : null;
                bool valid = e.Target.ValueName.ToUpperInvariant() switch
                {
                    "MESSAGENUMBERLIMIT" => n is > 0 and <= 2048 &&
                        SafetyValidators.ValidateMsiRequest(true, (int)n, device.MsiCapability, device.MsiMaxSupported, device.SupportsIntx).IsValid,
                    "MSISUPPORTED" => n is 0 or 1 && SafetyValidators.ValidateMsiRequest(n == 1, null,
                        device.MsiCapability, device.MsiMaxSupported, device.SupportsIntx).IsValid,
                    "DEVICEPOLICY" => n <= 5,
                    "DEVICEPRIORITY" => n <= 3,
                    "ASSIGNMENTSETOVERRIDE" => SafetyValidators.ValidateAffinityMask(value.TryAsAffinityMask() ?? 0, 0, cpuCount).IsValid,
                    "*RSS" => n is 0 or 1,
                    "*RSSPROFILE" => n is >= 1 and <= 6,
                    "*RSSBASEPROCNUMBER" or "*RSSMAXPROCNUMBER" => n < cpuCount,
                    "*NUMRSSQUEUES" => n is > 0 and <= 2048,
                    "*MAXRSSPROCESSORS" => n > 0 && n <= cpuCount,
                    _ => false
                };
                if (!valid) throw new InvalidDataException($"Unsupported {e.Target.ValueName} for {device.FriendlyName}.");
            }

            if (group.Any(e => e.RequiresWrite && e.Target.OperationKind == OperationKind.NetworkRssValue))
            {
                if (device.NetworkDetails is not { } nic) throw new InvalidDataException("RSS adapter is unavailable.");
                int? Resolve(string name, int? fallback)
                {
                    var item = group.FirstOrDefault(e => e.Target.ValueName.Equals(name, StringComparison.OrdinalIgnoreCase));
                    if (item is null) return fallback;
                    if (item.Proposed.DwordValue is uint raw) return checked((int)raw);
                    return int.TryParse(item.Proposed.StringValue, NumberStyles.None, CultureInfo.InvariantCulture, out int n) ? n : null;
                }
                var first = Resolve("*RssBaseProcNumber", nic.RegistryRss.BaseProcessor);
                var last = Resolve("*RssMaxProcNumber", nic.RegistryRss.MaxProcessor);
                var profile = Resolve("*RSSProfile", nic.RegistryRss.Profile);
                if (first > last || (profile == 6 && (first.HasValue || last.HasValue)))
                    throw new InvalidDataException("Incompatible RSS processor bounds or Balanced profile.");
            }

            var policy = group.FirstOrDefault(e => e.Target.ValueName.Equals("DevicePolicy", StringComparison.OrdinalIgnoreCase));
            var mask = group.FirstOrDefault(e => e.Target.ValueName.Equals("AssignmentSetOverride", StringComparison.OrdinalIgnoreCase));
            if (policy?.RequiresWrite == true || mask?.RequiresWrite == true)
            {
                var specified = policy is null ? device.IrqPolicy == IrqPolicy.SpecifiedProcessors :
                    policy.Proposed.DwordValue == (uint)IrqPolicy.SpecifiedProcessors;
                if (specified && (mask is null ? device.AffinityMask : mask.Proposed.TryAsAffinityMask()) is null or 0)
                    throw new InvalidDataException("Selected CPUs requires an affinity mask.");
            }
        }
    }
}
