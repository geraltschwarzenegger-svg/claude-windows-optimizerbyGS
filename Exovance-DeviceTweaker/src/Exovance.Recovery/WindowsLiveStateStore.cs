using Exovance.Core;
using Exovance.Windows;

namespace Exovance.Recovery;

public sealed class WindowsLiveStateStore(Func<CpuTopologySnapshot?>? inspectTopology = null) : IStateStore
{
    private const string NetworkClass = @"SYSTEM\CurrentControlSet\Control\Class\{4d36e972-e325-11ce-bfc1-08002be10318}\";

    // A restore document is data, never authority to access an arbitrary HKLM value.
    // Revalidate the device binding on every access, including rollback after a hotplug.
    private static string? CheckTarget(SettingTarget target)
    {
        if (target.OperationKind == OperationKind.KernelReservedCpuSets)
        {
            if (target.GroupNumber != 0 ||
                !target.DeviceInstanceId.Equals(ReservedCpuSetsCodec.CanonicalDeviceId, StringComparison.OrdinalIgnoreCase) ||
                !target.KeyPath.Equals(ReservedCpuSetsCodec.RegistryKeyPath, StringComparison.OrdinalIgnoreCase) ||
                !target.ValueName.Equals(ReservedCpuSetsCodec.RegistryValueName, StringComparison.OrdinalIgnoreCase))
            {
                return "Invalid ReservedCpuSets kernel target path.";
            }
            return null;
        }

        if (target.GroupNumber != 0 || !SafetyValidators.ValidatePciInstanceId(target.DeviceInstanceId).IsValid)
            return "Expected a PCI instance and processor group 0.";

        string name = target.ValueName.ToUpperInvariant();
        if (target.OperationKind == OperationKind.RegistryValue)
        {
            string? suffix = name switch
            {
                "MSISUPPORTED" or "MESSAGENUMBERLIMIT" => "MessageSignaledInterruptProperties",
                "DEVICEPOLICY" or "DEVICEPRIORITY" or "ASSIGNMENTSETOVERRIDE" => "Affinity Policy",
                _ => null
            };
            var expected = $@"SYSTEM\CurrentControlSet\Enum\{target.DeviceInstanceId}\Device Parameters\Interrupt Management\{suffix}";
            if (suffix is null || !expected.Equals(target.KeyPath, StringComparison.OrdinalIgnoreCase))
                return "Invalid PCI interrupt setting or device path.";
        }
        else if (target.OperationKind == OperationKind.NetworkRssValue)
        {
            if (name is not ("*RSS" or "*RSSPROFILE" or "*RSSBASEPROCNUMBER" or "*RSSMAXPROCNUMBER" or "*NUMRSSQUEUES" or "*MAXRSSPROCESSORS")
                || !target.KeyPath.StartsWith(NetworkClass, StringComparison.OrdinalIgnoreCase)
                || target.KeyPath.Length != NetworkClass.Length + 4
                || !target.KeyPath[NetworkClass.Length..].All(char.IsAsciiDigit))
                return "Invalid network adapter setting or class path.";
        }
        else if (target.OperationKind == OperationKind.DriverBaselineGuard)
        {
            if (name is not "DRIVERVERSION"
                || !target.KeyPath.StartsWith(NetworkClass, StringComparison.OrdinalIgnoreCase)
                || target.KeyPath.Length != NetworkClass.Length + 4
                || !target.KeyPath[NetworkClass.Length..].All(char.IsAsciiDigit))
                return "Invalid driver baseline guard path.";
        }
        else
        {
            return "Unsupported target operation.";
        }

        string? driver = NativeCfgMgrAndUsbApi.TryGetDevNodeStringProperty(
            target.DeviceInstanceId, in NativeCfgMgrAndUsbApi.DevPkeyDriver);
        if (string.IsNullOrEmpty(driver)) return "PCI device or driver is no longer available.";
        if (target.OperationKind is OperationKind.NetworkRssValue or OperationKind.DriverBaselineGuard &&
            !target.KeyPath.Equals($@"SYSTEM\CurrentControlSet\Control\Class\{driver}", StringComparison.OrdinalIgnoreCase))
            return "RSS class key no longer belongs to this adapter.";
        return null;
    }

    internal static bool SupportsValue(SettingTarget target, StateValue value)
    {
        if (value.Kind == StateValueKind.Absent) return true;
        if (target.OperationKind == OperationKind.KernelReservedCpuSets)
        {
            return value.Kind == StateValueKind.Binary &&
                   value.BinaryValue is { Length: 8 };
        }
        if (target.OperationKind == OperationKind.DriverBaselineGuard)
        {
            return value.Kind == StateValueKind.Text && !string.IsNullOrWhiteSpace(value.StringValue);
        }
        if (target.OperationKind == OperationKind.NetworkRssValue)
        {
            // Different drivers use REG_SZ (including empty string) or REG_DWORD. Preserve the observed type.
            return value.Kind == StateValueKind.Dword ||
                   (value.Kind == StateValueKind.Text &&
                    (string.IsNullOrEmpty(value.StringValue) ||
                     uint.TryParse(value.StringValue,
                         System.Globalization.NumberStyles.None, System.Globalization.CultureInfo.InvariantCulture, out _)));
        }
        if (target.ValueName.Equals("AssignmentSetOverride", StringComparison.OrdinalIgnoreCase))
            return value.Kind is StateValueKind.Dword or StateValueKind.Qword ||
                   (value.Kind == StateValueKind.Binary && value.BinaryValue is { Length: > 0 and <= 8 });
        return value.Kind == StateValueKind.Dword;
    }

    public StateValue Read(SettingTarget target)
    {
        ArgumentNullException.ThrowIfNull(target);
        if (CheckTarget(target) is string error) return StateValue.Unknown(error);
        var value = WindowsRegistryStateStore.ReadHklmValue(target.KeyPath, target.ValueName);
        return value.Kind == StateValueKind.Unknown || SupportsValue(target, value)
            ? value
            : StateValue.Unknown("Unexpected registry format for this setting.");
    }

    public void Write(SettingTarget target, StateValue value)
    {
        ArgumentNullException.ThrowIfNull(target);
        ArgumentNullException.ThrowIfNull(value);
        if (target.OperationKind == OperationKind.DriverBaselineGuard)
            throw new InvalidOperationException("DriverBaselineGuard is strictly read-only and cannot be written.");
        if (CheckTarget(target) is string error) throw new InvalidOperationException(error);
        if (!SupportsValue(target, value)) throw new InvalidOperationException("Unsupported value for this setting.");
        if (target.OperationKind == OperationKind.KernelReservedCpuSets)
        {
            var validation = ReservedCpuSetsGuard.Validate(inspectTopology?.Invoke(), value);
            if (!validation.IsValid) throw new InvalidOperationException(validation.ErrorMessage);
        }
        WindowsRegistryStateStore.WriteHklmValue(target.KeyPath, target.ValueName, value);
    }
}
