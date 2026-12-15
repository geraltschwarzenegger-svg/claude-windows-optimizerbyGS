using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;

namespace Exovance.Windows;

public static partial class NativeCfgMgrAndUsbApi
{
    public const uint CrSuccess = 0;
    public const uint CrBufferSmall = 0x0000001A;
    public const uint CmLocateDevnodeNormal = 0x00000000;
    public const uint CmLocateDevnodePhantom = 0x00000001;
    public const uint DevPropTypeUInt32 = 0x00000007;
    public const uint DevPropTypeFileTime = 0x00000010;
    public const uint DevPropTypeString = 0x00000012;
    public const uint DevPropTypeStringList = 0x00002012;

    [StructLayout(LayoutKind.Sequential)]
    public struct DevPropKey
    {
        public Guid FmtId;
        public uint Pid;
    }

    // Cached raw USB iProduct string from usbhub3.sys (turns "Составное USB устройство" into real hardware product name!)
    public static readonly DevPropKey DevPkeyBusReportedDeviceDesc =
        new() { FmtId = new Guid(0x540b947e, 0x8b40, 0x45bc, 0xa8, 0xa2, 0x6a, 0x0b, 0x89, 0x4c, 0xbd, 0xa2), Pid = 4 };

    public static readonly DevPropKey DevPkeyDeviceDesc =
        new() { FmtId = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Pid = 2 };

    public static readonly DevPropKey DevPkeyHardwareIds =
        new() { FmtId = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Pid = 3 };

    public static readonly DevPropKey DevPkeyService =
        new() { FmtId = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Pid = 6 };

    public static readonly DevPropKey DevPkeyClass =
        new() { FmtId = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Pid = 9 };

    public static readonly DevPropKey DevPkeyDriver =
        new() { FmtId = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Pid = 11 };

    public static readonly DevPropKey DevPkeyFriendlyName =
        new() { FmtId = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Pid = 14 };

    // Driver metadata DEVPKEY_Device_Driver* ({a8b865dd-2e3d-4094-ad97-e593a70c75d6})
    public static readonly DevPropKey DevPkeyDriverDate =
        new() { FmtId = new Guid("a8b865dd-2e3d-4094-ad97-e593a70c75d6"), Pid = 2 };

    public static readonly DevPropKey DevPkeyDriverVersion =
        new() { FmtId = new Guid("a8b865dd-2e3d-4094-ad97-e593a70c75d6"), Pid = 3 };

    public static readonly DevPropKey DevPkeyDriverDesc =
        new() { FmtId = new Guid("a8b865dd-2e3d-4094-ad97-e593a70c75d6"), Pid = 4 };

    public static readonly DevPropKey DevPkeyDriverInfPath =
        new() { FmtId = new Guid("a8b865dd-2e3d-4094-ad97-e593a70c75d6"), Pid = 5 };

    public static readonly DevPropKey DevPkeyDriverInfSection =
        new() { FmtId = new Guid("a8b865dd-2e3d-4094-ad97-e593a70c75d6"), Pid = 6 };

    public static readonly DevPropKey DevPkeyDriverProvider =
        new() { FmtId = new Guid("a8b865dd-2e3d-4094-ad97-e593a70c75d6"), Pid = 9 };

    // DEVPKEY_Device_ProblemCode ({4340a6c5-93fa-4706-972c-7b648008a5a7}, 3)
    public static readonly DevPropKey DevPkeyProblemCode =
        new() { FmtId = new Guid("4340a6c5-93fa-4706-972c-7b648008a5a7"), Pid = 3 };

    public const uint GenericWrite = 0x40000000;
    public const uint GenericRead = 0x80000000;
    public const uint FileShareRead = 0x00000001;
    public const uint FileShareWrite = 0x00000002;
    public const uint OpenExisting = 3;

    // Standard Windows USB Hub & Host Controller IOCTLs (usbioctl.h)
    public const uint IoctlUsbGetRootHubName = 0x00220408;
    public const uint IoctlUsbGetNodeInformation = 0x00220408;
    public const uint IoctlUsbGetNodeConnectionName = 0x00220414;
    public const uint IoctlUsbGetDescriptorFromNodeConnection = 0x00220410;
    public const uint IoctlUsbGetNodeConnectionDriverKeyName = 0x00220420;
    public const uint IoctlUsbGetNodeConnectionInfoV1 = 0x00220448;
    public const uint IoctlUsbGetNodeConnectionInfoV2 = 0x0022045C;
    public const uint IoctlGetHcdDriverKeyName = 0x00220424;

    // USB_PROTOCOLS flags for EX_V2
    public const uint UsbProtocol110 = 0x01;
    public const uint UsbProtocol200 = 0x02;
    public const uint UsbProtocol300 = 0x04;

    // USB_NODE_CONNECTION_INFORMATION_EX_V2_FLAGS
    public const uint DeviceIsOperatingAtSuperSpeedOrHigher = 0x01;
    public const uint DeviceIsSuperSpeedCapableOrHigher = 0x02;
    public const uint DeviceIsOperatingAtSuperSpeedPlusOrHigher = 0x04;
    public const uint DeviceIsSuperSpeedPlusCapableOrHigher = 0x08;

    [LibraryImport("cfgmgr32.dll", StringMarshalling = StringMarshalling.Utf16)]
    private static partial uint CM_Locate_DevNodeW(out uint pdnDevInst, string pDeviceID, uint ulFlags);

    [LibraryImport("cfgmgr32.dll")]
    private static partial uint CM_Get_Parent(out uint pdnDevInst, uint dnDevInst, uint ulFlags);

    [LibraryImport("cfgmgr32.dll")]
    private static partial uint CM_Get_Child(out uint pdnDevInst, uint dnDevInst, uint ulFlags);

    [LibraryImport("cfgmgr32.dll")]
    private static partial uint CM_Get_Sibling(out uint pdnDevInst, uint dnDevInst, uint ulFlags);

    [LibraryImport("cfgmgr32.dll")]
    private static unsafe partial uint CM_Get_DevNode_PropertyW(
        uint dnDevInst,
        in DevPropKey propertyKey,
        out uint propertyType,
        byte* propertyBuffer,
        ref uint propertyBufferSize,
        uint ulFlags);

    [LibraryImport("cfgmgr32.dll")]
    private static partial uint CM_Get_Device_ID_Size(out uint pulLen, uint dnDevInst, uint ulFlags);

    [LibraryImport("cfgmgr32.dll", StringMarshalling = StringMarshalling.Utf16)]
    private static unsafe partial uint CM_Get_Device_IDW(uint dnDevInst, char* buffer, uint bufferLen, uint ulFlags);

    [LibraryImport("kernel32.dll", SetLastError = true, StringMarshalling = StringMarshalling.Utf16)]
    private static partial SafeFileHandle CreateFileW(
        string lpFileName,
        uint dwDesiredAccess,
        uint dwShareMode,
        nint lpSecurityAttributes,
        uint dwCreationDisposition,
        uint dwFlagsAndAttributes,
        nint hTemplateFile);

    [LibraryImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static unsafe partial bool DeviceIoControl(
        SafeFileHandle hDevice,
        uint dwIoControlCode,
        byte* lpInBuffer,
        uint nInBufferSize,
        byte* lpOutBuffer,
        uint nOutBufferSize,
        out uint lpBytesReturned,
        nint lpOverlapped);

    public static SafeFileHandle OpenDeviceHandle(string devicePath)
    {
        return CreateFileW(
            devicePath,
            GenericWrite,
            FileShareRead | FileShareWrite,
            nint.Zero,
            OpenExisting,
            0,
            nint.Zero);
    }

    public static string? TryGetDeviceId(uint devInst)
    {
        if (CM_Get_Device_ID_Size(out uint len, devInst, 0) != CrSuccess || len == 0)
        {
            return null;
        }

        var buf = new char[len + 1];
        unsafe
        {
            fixed (char* ptr = buf)
            {
                if (CM_Get_Device_IDW(devInst, ptr, len + 1, 0) != CrSuccess)
                {
                    return null;
                }

                return new string(ptr).TrimEnd('\0');
            }
        }
    }

    public static string? TryGetParentInstanceId(string deviceInstanceId)
    {
        if (string.IsNullOrWhiteSpace(deviceInstanceId))
        {
            return null;
        }

        if (CM_Locate_DevNodeW(out uint devInst, deviceInstanceId, CmLocateDevnodeNormal) != CrSuccess &&
            CM_Locate_DevNodeW(out devInst, deviceInstanceId, CmLocateDevnodePhantom) != CrSuccess)
        {
            return null;
        }

        if (CM_Get_Parent(out uint parentInst, devInst, 0) != CrSuccess)
        {
            return null;
        }

        return TryGetDeviceId(parentInst);
    }

    public static IReadOnlyList<string> WalkAncestorChain(string deviceInstanceId, int maxDepth = 16)
    {
        var chain = new List<string>();
        var current = deviceInstanceId?.Trim();
        var visited = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

        for (int i = 0; i < maxDepth && !string.IsNullOrWhiteSpace(current); i++)
        {
            if (!visited.Add(current))
            {
                break;
            }

            chain.Add(current);
            var parent = TryGetParentInstanceId(current);
            if (string.IsNullOrWhiteSpace(parent) ||
                parent.Equals("HTREE\\ROOT\\0", StringComparison.OrdinalIgnoreCase))
            {
                break;
            }

            current = parent;
        }

        return chain;
    }

    public sealed record DevNodeDescendantInfo(
        string InstanceId,
        string? BusReportedDesc,
        string? FriendlyName,
        string? DeviceDesc,
        string? PnpClass,
        string? Service);

    public static string? TryGetDevNodeStringProperty(string deviceInstanceId, in DevPropKey key)
    {
        if (string.IsNullOrWhiteSpace(deviceInstanceId)) return null;
        if (CM_Locate_DevNodeW(out uint devInst, deviceInstanceId, CmLocateDevnodeNormal) != CrSuccess)
        {
            return null;
        }
        return TryGetDevNodeStringPropertyByHandle(devInst, in key);
    }

    public static string? TryGetDevNodeStringPropertyByHandle(uint devInst, in DevPropKey key)
    {
        uint size = 0;
        unsafe
        {
            uint rc = CM_Get_DevNode_PropertyW(devInst, in key, out uint propType, null, ref size, 0);
            if (rc != CrBufferSmall || size < 2 || size > 8192)
            {
                return null;
            }

            var buf = new byte[size];
            fixed (byte* ptr = buf)
            {
                if (CM_Get_DevNode_PropertyW(devInst, in key, out propType, ptr, ref size, 0) != CrSuccess)
                {
                    return null;
                }
            }

            if (propType == DevPropTypeString)
            {
                var str = System.Text.Encoding.Unicode.GetString(buf, 0, (int)size).TrimEnd('\0').Trim();
                return string.IsNullOrWhiteSpace(str) ? null : str;
            }

            if (propType == DevPropTypeStringList)
            {
                var raw = System.Text.Encoding.Unicode.GetString(buf, 0, (int)size);
                var first = raw.Split('\0', StringSplitOptions.RemoveEmptyEntries).FirstOrDefault()?.Trim();
                return string.IsNullOrWhiteSpace(first) ? null : first;
            }

            return null;
        }
    }

    public static DateTimeOffset? TryGetDevNodeFileTimeProperty(string deviceInstanceId, in DevPropKey key)
    {
        if (string.IsNullOrWhiteSpace(deviceInstanceId)) return null;
        if (CM_Locate_DevNodeW(out uint devInst, deviceInstanceId, CmLocateDevnodeNormal) != CrSuccess) return null;

        uint size = 8;
        var buf = new byte[8];
        unsafe
        {
            fixed (byte* ptr = buf)
            {
                if (CM_Get_DevNode_PropertyW(devInst, in key, out uint propType, ptr, ref size, 0) != CrSuccess ||
                    propType != DevPropTypeFileTime || size < 8)
                {
                    return null;
                }
            }
        }

        long ft = BitConverter.ToInt64(buf, 0);
        if (ft <= 0) return null;
        try
        {
            return DateTimeOffset.FromFileTime(ft).ToUniversalTime();
        }
        catch (ArgumentOutOfRangeException)
        {
            return null;
        }
    }

    public static uint? TryGetDevNodeUInt32Property(string deviceInstanceId, in DevPropKey key)
    {
        if (string.IsNullOrWhiteSpace(deviceInstanceId)) return null;
        if (CM_Locate_DevNodeW(out uint devInst, deviceInstanceId, CmLocateDevnodeNormal) != CrSuccess) return null;

        uint size = 4;
        var buf = new byte[4];
        unsafe
        {
            fixed (byte* ptr = buf)
            {
                if (CM_Get_DevNode_PropertyW(devInst, in key, out uint propType, ptr, ref size, 0) != CrSuccess ||
                    propType != DevPropTypeUInt32 || size < 4)
                {
                    return null;
                }
            }
        }

        return BitConverter.ToUInt32(buf, 0);
    }

    /// <summary>
    /// Queries a USB Host Controller for its Root Hub symbolic link name via IOCTL_USB_GET_ROOT_HUB_NAME (USBView enum.c).
    /// </summary>
    public static string? TryGetRootHubSymbolicLink(SafeFileHandle hcdHandle)
    {
        var buf = new byte[520];
        if (!TryDeviceIoControl(hcdHandle, IoctlUsbGetRootHubName, buf, out uint ret) || ret <= 6)
        {
            return null;
        }

        uint actualLen = BitConverter.ToUInt32(buf, 0);
        int maxBytes = Math.Min((int)ret - 4, buf.Length - 4);
        if (actualLen <= 4 || maxBytes <= 2) return null;
        int strBytes = Math.Min(maxBytes, (int)actualLen - 4);
        string name = System.Text.Encoding.Unicode.GetString(buf, 4, strBytes).TrimEnd('\0').Trim();
        return string.IsNullOrWhiteSpace(name) ? null : name;
    }

    /// <summary>
    /// Queries a USB Hub port for a downstream external hub symbolic link name via IOCTL_USB_GET_NODE_CONNECTION_NAME (USBView enum.c).
    /// </summary>
    public static string? TryGetExternalHubSymbolicLink(SafeFileHandle hubHandle, int portNumber)
    {
        var buf = new byte[520];
        BitConverter.GetBytes(portNumber).CopyTo(buf, 0);
        if (!TryDeviceIoControl(hubHandle, IoctlUsbGetNodeConnectionName, buf, out uint ret) || ret <= 10)
        {
            return null;
        }

        uint actualLen = BitConverter.ToUInt32(buf, 4);
        int maxBytes = Math.Min((int)ret - 8, buf.Length - 8);
        if (actualLen <= 8 || maxBytes <= 2) return null;
        int strBytes = Math.Min(maxBytes, (int)actualLen - 8);
        string name = System.Text.Encoding.Unicode.GetString(buf, 8, strBytes).TrimEnd('\0').Trim();
        return string.IsNullOrWhiteSpace(name) ? null : name;
    }

    public static IReadOnlyList<DevNodeDescendantInfo> WalkDescendants(string deviceInstanceId, int maxDepth = 4)
    {
        var list = new List<DevNodeDescendantInfo>();
        if (string.IsNullOrWhiteSpace(deviceInstanceId)) return list;
        if (CM_Locate_DevNodeW(out uint rootInst, deviceInstanceId, CmLocateDevnodeNormal) != CrSuccess)
        {
            return list;
        }

        WalkChildrenRecursive(rootInst, 1, maxDepth, list);
        return list;
    }

    private static void WalkChildrenRecursive(uint parentInst, int depth, int maxDepth, List<DevNodeDescendantInfo> sink)
    {
        if (depth > maxDepth || sink.Count >= 64) return;
        if (CM_Get_Child(out uint child, parentInst, 0) != CrSuccess) return;

        uint cur = child;
        while (true)
        {
            var id = TryGetDeviceId(cur);
            if (!string.IsNullOrWhiteSpace(id))
            {
                sink.Add(new DevNodeDescendantInfo(
                    id,
                    TryGetDevNodeStringPropertyByHandle(cur, in DevPkeyBusReportedDeviceDesc),
                    TryGetDevNodeStringPropertyByHandle(cur, in DevPkeyFriendlyName),
                    TryGetDevNodeStringPropertyByHandle(cur, in DevPkeyDeviceDesc),
                    TryGetDevNodeStringPropertyByHandle(cur, in DevPkeyClass),
                    TryGetDevNodeStringPropertyByHandle(cur, in DevPkeyService)));
            }

            WalkChildrenRecursive(cur, depth + 1, maxDepth, sink);

            if (CM_Get_Sibling(out uint nextSibling, cur, 0) != CrSuccess)
            {
                break;
            }
            cur = nextSibling;
        }
    }

    public static bool TryDeviceIoControl(SafeFileHandle handle, uint ioctl, byte[] inOutBuffer, out uint bytesReturned)
    {
        ArgumentNullException.ThrowIfNull(handle);
        ArgumentNullException.ThrowIfNull(inOutBuffer);

        unsafe
        {
            fixed (byte* ptr = inOutBuffer)
            {
                return DeviceIoControl(
                    handle,
                    ioctl,
                    ptr,
                    (uint)inOutBuffer.Length,
                    ptr,
                    (uint)inOutBuffer.Length,
                    out bytesReturned,
                    nint.Zero);
            }
        }
    }
}
