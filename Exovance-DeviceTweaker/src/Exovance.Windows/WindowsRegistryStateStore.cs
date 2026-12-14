using System.Globalization;
using System.Security;
using Exovance.Core;
using Microsoft.Win32;

namespace Exovance.Windows;

public sealed class WindowsRegistryStateStore
{
    public static StateValue ReadHklmValue(string subKeyPath, string valueName)
    {
        if (string.IsNullOrWhiteSpace(subKeyPath) || string.IsNullOrWhiteSpace(valueName))
        {
            return StateValue.Unknown("Empty registry key or value name.");
        }

        try
        {
            using var baseKey = RegistryKey.OpenBaseKey(RegistryHive.LocalMachine, RegistryView.Registry64);
            using var key = baseKey.OpenSubKey(subKeyPath, writable: false);
            if (key is null)
            {
                return StateValue.Absent();
            }

            var raw = key.GetValue(valueName, null, RegistryValueOptions.DoNotExpandEnvironmentNames);
            if (raw is null)
            {
                // GetValue also returns the default for unsupported registry types.
                // Treat those as unreadable, otherwise rollback would delete an existing value.
                return key.GetValueNames().Contains(valueName, StringComparer.OrdinalIgnoreCase)
                    ? StateValue.Unknown("Registry value exists but cannot be read losslessly.")
                    : StateValue.Absent();
            }

            var kind = key.GetValueKind(valueName);
            return kind switch
            {
                RegistryValueKind.DWord => StateValue.Dword(unchecked((uint)Convert.ToInt32(raw, CultureInfo.InvariantCulture))),
                RegistryValueKind.QWord => StateValue.Qword(unchecked((ulong)Convert.ToInt64(raw, CultureInfo.InvariantCulture))),
                RegistryValueKind.Binary when raw is byte[] bytes => StateValue.Binary(bytes),
                RegistryValueKind.String when raw is string text => StateValue.Text(text),
                // Service ImagePath is read-only diagnostics. REG_EXPAND_SZ cannot be
                // restored as REG_SZ, so never allow it into a writable snapshot.
                RegistryValueKind.ExpandString when raw is string path &&
                    valueName.Equals("ImagePath", StringComparison.OrdinalIgnoreCase) => StateValue.Text(path),
                _ => StateValue.Unknown($"Unsupported RegistryValueKind: {kind}")
            };
        }
        catch (SecurityException ex)
        {
            return StateValue.Unknown($"Access denied: {ex.Message}");
        }
        catch (UnauthorizedAccessException ex)
        {
            return StateValue.Unknown($"Unauthorized: {ex.Message}");
        }
        catch (Exception ex)
        {
            return StateValue.Unknown($"Registry read error: {ex.Message}");
        }
    }

    public static void WriteHklmValue(string subKeyPath, string valueName, StateValue value)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(subKeyPath);
        ArgumentException.ThrowIfNullOrWhiteSpace(valueName);
        ArgumentNullException.ThrowIfNull(value);

        using var baseKey = RegistryKey.OpenBaseKey(RegistryHive.LocalMachine, RegistryView.Registry64);
        if (value.Kind == StateValueKind.Absent)
        {
            using var existingKey = baseKey.OpenSubKey(subKeyPath, writable: true);
            existingKey?.DeleteValue(valueName, throwOnMissingValue: false);
            return;
        }

        using var key = baseKey.CreateSubKey(subKeyPath, writable: true)
                        ?? throw new InvalidOperationException($"Failed to open or create HKLM\\{subKeyPath}.");

        switch (value.Kind)
        {
            case StateValueKind.Dword:
                key.SetValue(valueName, unchecked((int)value.DwordValue!.Value), RegistryValueKind.DWord);
                break;
            case StateValueKind.Qword:
                key.SetValue(valueName, unchecked((long)value.QwordValue!.Value), RegistryValueKind.QWord);
                break;
            case StateValueKind.Binary:
                key.SetValue(valueName, value.BinaryValue ?? Array.Empty<byte>(), RegistryValueKind.Binary);
                break;
            case StateValueKind.Text:
                key.SetValue(valueName, value.StringValue ?? string.Empty, RegistryValueKind.String);
                break;
            default:
                throw new InvalidOperationException($"Cannot write StateValueKind.{value.Kind} to registry.");
        }
    }
}
