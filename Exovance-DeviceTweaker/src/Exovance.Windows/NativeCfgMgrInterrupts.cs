using System.Runtime.InteropServices;
using Microsoft.Win32;
using Microsoft.Win32.SafeHandles;
using Exovance.Core;

namespace Exovance.Windows;

public static partial class NativeCfgMgrAndUsbApi
{
    // pciprop.h, devpkey.h. Query only the target devnode, never an upstream bridge.
    private static readonly Guid PciProperties = new("3AB22E31-8264-4B4E-9AF5-A8D2D8E33E62");
    private static readonly DevPropKey PdoName =
        new() { FmtId = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Pid = 16 };

    private static unsafe uint? ReadPciProperty(uint node, uint property)
    {
        const uint devPropTypeUint32 = 7;
        uint value = 0, size = sizeof(uint);
        var key = new DevPropKey { FmtId = PciProperties, Pid = property };
        return CM_Get_DevNode_PropertyW(node, in key, out uint type, (byte*)&value, ref size, 0) == CrSuccess
            && type == devPropTypeUint32 && size == sizeof(uint) ? value : null;
    }

    public static (MsiCapability Capability, int? Maximum, bool SupportsIntx) ReadInterruptCapabilities(string id)
    {
        if (string.IsNullOrWhiteSpace(id) || !id.StartsWith(@"PCI\", StringComparison.OrdinalIgnoreCase) ||
            CM_Locate_DevNodeW(out uint node, id, CmLocateDevnodeNormal) != CrSuccess)
        {
            return default;
        }

        return DecodeInterruptCapabilities(ReadPciProperty(node, 14), ReadPciProperty(node, 15));
    }

    public static (MsiCapability Capability, int? Maximum, bool SupportsIntx) DecodeInterruptCapabilities(
        uint? support, uint? maximum)
    {
        // None disables MSI edits when Windows does not supply capabilities.
        if (support is not (>= 1 and <= 7)) return default;
        var mask = support.Value;
        var mode = (mask & 4) != 0 ? MsiCapability.MsiX :
            (mask & 2) != 0 ? MsiCapability.Msi : MsiCapability.None;
        int? max = mode != MsiCapability.None && maximum is > 0 and <= 2048 ? (int)maximum : null;
        return (mode, max, (mask & 1) != 0);
    }

    [LibraryImport("cfgmgr32.dll")]
    private static partial uint CM_Get_DevNode_Status(out uint status, out uint problem, uint node, uint flags);

    [LibraryImport("advapi32.dll", StringMarshalling = StringMarshalling.Utf16)]
    private static unsafe partial int RegQueryValueExW(SafeRegistryHandle key, string name, nint reserved,
        out uint type, byte* buffer, ref uint size);

    private static bool IsStarted(uint node) =>
        CM_Get_DevNode_Status(out uint status, out uint problem, node, 0) == CrSuccess &&
        (status & 8) != 0 && problem == 0;

    // RegistryKey.GetValue does not expose REG_RESOURCE_LIST (8).
    private static unsafe byte[]? ReadResources(SafeRegistryHandle key, string name)
    {
        uint size = 0;
        int status = RegQueryValueExW(key, name, 0, out uint type, null, ref size);
        if (status == 2) return null;
        if (status != 0 || type != 8 || size is < 20 or > 524288) return [];
        var bytes = new byte[size];
        fixed (byte* ptr = bytes)
        {
            return RegQueryValueExW(key, name, 0, out type, ptr, ref size) == 0 &&
                   type == 8 && size == bytes.Length ? bytes : [];
        }
    }

    public static (byte[]? Raw, byte[]? Translated) ReadInterruptResources(string id)
    {
        if (string.IsNullOrWhiteSpace(id) || !Environment.Is64BitOperatingSystem ||
            CM_Locate_DevNodeW(out uint node, id, CmLocateDevnodeNormal) != CrSuccess || !IsStarted(node))
            return default;

        var pdo = TryGetDevNodeStringPropertyByHandle(node, in PdoName);
        if (pdo is null || !pdo.StartsWith(@"\Device\", StringComparison.OrdinalIgnoreCase)) return default;

        using var root = RegistryKey.OpenBaseKey(RegistryHive.LocalMachine, RegistryView.Registry64);
        using var map = root.OpenSubKey(@"HARDWARE\RESOURCEMAP\PnP Manager\PnpManager");
        if (map is null) return default;
        string rawName = pdo + ".Raw", translatedName = pdo + ".Translated";
        var raw = ReadResources(map.Handle, rawName);
        var translated = ReadResources(map.Handle, translatedName);
        // Reject failed reads or a changing resource assignment during hotplug/rebalance.
        if (raw is { Length: 0 } || translated is { Length: 0 } ||
            !Same(raw, ReadResources(map.Handle, rawName)) ||
            !Same(translated, ReadResources(map.Handle, translatedName)) || !IsStarted(node))
            return default;
        return (raw, translated);

        static bool Same(byte[]? a, byte[]? b) =>
            a is null ? b is null : b is not null && a.AsSpan().SequenceEqual(b);
    }
}
