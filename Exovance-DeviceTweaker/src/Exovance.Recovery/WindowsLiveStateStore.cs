using Exovance.Core;
using Exovance.Windows;

namespace Exovance.Recovery;

public sealed class WindowsLiveStateStore : IStateStore
{
    public StateValue Read(SettingTarget target)
    {
        ArgumentNullException.ThrowIfNull(target);

        return target.OperationKind switch
        {
            OperationKind.RegistryValue or OperationKind.NetworkRssValue =>
                WindowsRegistryStateStore.ReadHklmValue(target.KeyPath, target.ValueName),
            OperationKind.WmiPowerSaving =>
                StateValue.Unknown("WMI PowerSaving live read requires specialized WMI adapter."),
            _ => StateValue.Unknown($"Unsupported operation kind: {target.OperationKind}")
        };
    }

    public void Write(SettingTarget target, StateValue value)
    {
        ArgumentNullException.ThrowIfNull(target);
        ArgumentNullException.ThrowIfNull(value);

        if (target.OperationKind == OperationKind.RegistryValue &&
            target.DeviceInstanceId.StartsWith("PCI\\", StringComparison.OrdinalIgnoreCase))
        {
            var check = SafetyValidators.ValidatePciInstanceId(target.DeviceInstanceId);
            if (!check.IsValid)
            {
                throw new InvalidOperationException(check.ErrorMessage);
            }
        }

        if (target.OperationKind is OperationKind.RegistryValue or OperationKind.NetworkRssValue)
        {
            WindowsRegistryStateStore.WriteHklmValue(target.KeyPath, target.ValueName, value);
            return;
        }

        throw new NotSupportedException($"Write for {target.OperationKind} must go through a verified WMI provider.");
    }
}
