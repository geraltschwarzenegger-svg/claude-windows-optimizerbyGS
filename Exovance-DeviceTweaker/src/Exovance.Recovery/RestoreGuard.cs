using Exovance.Core;
using System.Globalization;

namespace Exovance.Recovery;

// Validate imported values as well as their paths before opening the restore preview.
public static class RestoreGuard
{
    public static void Check(
        ExecutionPlan plan,
        IReadOnlyList<PciDeviceSnapshot> devices,
        int cpuCount,
        CpuTopologySnapshot? topology = null)
    {
        ArgumentNullException.ThrowIfNull(plan);
        ArgumentNullException.ThrowIfNull(devices);

        foreach (var group in plan.Entries.GroupBy(e => e.Target.DeviceInstanceId, StringComparer.OrdinalIgnoreCase))
        {
            // Special allowlisted handling for Kernel ReservedCpuSets
            if (group.All(e => e.Target.OperationKind == OperationKind.KernelReservedCpuSets))
            {
                foreach (var e in group.Where(e => e.RequiresWrite))
                {
                    if (!e.Target.KeyPath.Equals(ReservedCpuSetsCodec.RegistryKeyPath, StringComparison.OrdinalIgnoreCase) ||
                        !e.Target.ValueName.Equals(ReservedCpuSetsCodec.RegistryValueName, StringComparison.OrdinalIgnoreCase) ||
                        e.Target.GroupNumber != 0)
                    {
                        throw new InvalidDataException("Unsupported ReservedCpuSets restore target.");
                    }

                    ValidateReservedCpuSetsRestore(e.Proposed, cpuCount, topology);
                }
                continue;
            }

            var device = devices.FirstOrDefault(d => d.InstanceId.Equals(group.Key, StringComparison.OrdinalIgnoreCase));
            if (device is null || device.AffinityGroup != 0 || device.GpuClass == GpuClass.Virtual ||
                device.NetworkDetails is { IsVirtual: true } or { DriverModel: NetworkDriverModel.Virtual })
                throw new InvalidDataException("Restore device is missing or read-only.");

            foreach (var e in group.Where(e => e.RequiresWrite))
            {
                var value = e.Proposed;
                if (value.Kind == StateValueKind.Absent) continue;
                bool isRss = e.Target.OperationKind == OperationKind.NetworkRssValue;
                uint? n = value.Kind == StateValueKind.Dword ? value.DwordValue :
                    isRss && value.Kind == StateValueKind.Text && uint.TryParse(value.StringValue, NumberStyles.None,
                        CultureInfo.InvariantCulture, out uint raw) ? raw : null;
                bool emptyRssText = isRss && value.Kind == StateValueKind.Text && string.IsNullOrEmpty(value.StringValue);
                bool valid = e.Target.ValueName.ToUpperInvariant() switch
                {
                    "MESSAGENUMBERLIMIT" => !isRss && value.Kind == StateValueKind.Dword && n is > 0 and <= 2048 &&
                        SafetyValidators.ValidateMsiRequest(true, (int)n, device.MsiCapability, device.MsiMaxSupported, device.SupportsIntx).IsValid,
                    "MSISUPPORTED" => !isRss && value.Kind == StateValueKind.Dword && n is 0 or 1 && SafetyValidators.ValidateMsiRequest(n == 1, null,
                        device.MsiCapability, device.MsiMaxSupported, device.SupportsIntx).IsValid,
                    "DEVICEPOLICY" => !isRss && value.Kind == StateValueKind.Dword && n <= 5,
                    "DEVICEPRIORITY" => !isRss && value.Kind == StateValueKind.Dword && n <= 3,
                    "ASSIGNMENTSETOVERRIDE" => !isRss && SafetyValidators.ValidateAffinityMask(value.TryAsAffinityMask() ?? 0, 0, cpuCount).IsValid,
                    "*RSS" => isRss && (emptyRssText || n is 0 or 1),
                    "*RSSPROFILE" => isRss && (emptyRssText || n is >= 1 and <= 6),
                    "*RSSBASEPROCNUMBER" or "*RSSMAXPROCNUMBER" => isRss && (emptyRssText || n < cpuCount),
                    "*NUMRSSQUEUES" => isRss && (emptyRssText || n is > 0 and <= 2048),
                    "*MAXRSSPROCESSORS" => isRss && (emptyRssText || (n > 0 && n <= cpuCount)),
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
                    if (item.Proposed.Kind == StateValueKind.Absent) return null;
                    if (item.Proposed.DwordValue is uint raw) return checked((int)raw);
                    return int.TryParse(item.Proposed.StringValue, NumberStyles.None, CultureInfo.InvariantCulture, out int n) ? n : null;
                }

                var rssEnabled = Resolve("*RSS", nic.RegistryRss.Enabled == true ? 1 : (nic.RegistryRss.Enabled == false ? 0 : null));
                if (rssEnabled != 0)
                {
                    var first = Resolve("*RssBaseProcNumber", nic.RegistryRss.BaseProcessor);
                    var last = Resolve("*RssMaxProcNumber", nic.RegistryRss.MaxProcessor);
                    var profile = Resolve("*RSSProfile", nic.RegistryRss.Profile);
                    bool writingExplicitBounds = group.Any(e => e.RequiresWrite &&
                        e.Proposed.Kind != StateValueKind.Absent &&
                        e.Target.ValueName is not null &&
                        (e.Target.ValueName.Equals("*RssBaseProcNumber", StringComparison.OrdinalIgnoreCase) ||
                         e.Target.ValueName.Equals("*RssMaxProcNumber", StringComparison.OrdinalIgnoreCase)));

                    if (first > last || (profile == 6 && writingExplicitBounds && (first.HasValue || last.HasValue)))
                        throw new InvalidDataException("Incompatible RSS processor bounds or Balanced profile.");
                }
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

    private static void ValidateReservedCpuSetsRestore(StateValue proposed, int cpuCount, CpuTopologySnapshot? topology)
    {
        if (proposed.Kind == StateValueKind.Absent) return;
        if (proposed.Kind != StateValueKind.Binary || proposed.BinaryValue is null)
            throw new InvalidDataException($"ReservedCpuSets restore requires REG_BINARY or Absent (got {proposed.Kind}).");

        if (topology is { IsMultiGroup: true } || (topology is not null && topology.ProcessorGroupCount > 1) || cpuCount > 64)
            throw new InvalidDataException("Restoring ReservedCpuSets is blocked on multi-group (>64 CPU) topologies (Read-Only).");

        if (proposed.BinaryValue.Length != 8)
            throw new InvalidDataException($"ReservedCpuSets restore requires an 8-byte REG_BINARY value (got {proposed.BinaryValue.Length} bytes).");

        if (topology is not null)
        {
            var decoded = ReservedCpuSetsCodec.Decode(proposed.BinaryValue, topology);
            if (decoded.OutOfRangeBitPositions.Count > 0)
                throw new InvalidDataException($"ReservedCpuSets backup references CPUs outside current topology ({topology.TotalLogicalCount} CPUs).");
            if (decoded.LogicalProcessors.Count >= topology.TotalLogicalCount ||
                (decoded.LogicalProcessors.Count > 0 && decoded.PhysicalCoreIds.Count >= topology.TotalPhysicalCores))
                throw new InvalidDataException("ReservedCpuSets backup would reserve all available CPUs/cores.");
            return;
        }

        ulong mask = BitConverter.ToUInt64(proposed.BinaryValue, 0);
        if (mask == 0) return;
        ulong validMask = cpuCount == 64 ? ulong.MaxValue : ((1UL << cpuCount) - 1UL);
        if ((mask & ~validMask) != 0)
            throw new InvalidDataException($"ReservedCpuSets backup mask 0x{mask:X} references CPUs outside 0..{cpuCount - 1}.");
        if (System.Numerics.BitOperations.PopCount(mask) >= cpuCount)
            throw new InvalidDataException("ReservedCpuSets backup would reserve all available logical CPUs.");
    }
}
