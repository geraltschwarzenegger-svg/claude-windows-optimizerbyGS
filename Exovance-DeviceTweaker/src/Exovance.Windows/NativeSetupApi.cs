using System.Runtime.InteropServices;

namespace Exovance.Windows;

public static partial class NativeSetupApi
{
    private const uint DigcfPresent = 0x00000002;
    private const uint DigcfDeviceInterface = 0x00000010;
    private static readonly nint InvalidHandleValue = new(-1);

    // GUID_DEVINTERFACE_USB_HUB = {F18A0E88-C30C-11D0-8815-00A0C906BED8}
    public static readonly Guid GuidDevInterfaceUsbHub = new("F18A0E88-C30C-11D0-8815-00A0C906BED8");

    // GUID_DEVINTERFACE_USB_HOST_CONTROLLER = {3ABF6F2D-71C4-462A-8A92-1E6861E6AF27}
    public static readonly Guid GuidDevInterfaceUsbHostController = new("3ABF6F2D-71C4-462A-8A92-1E6861E6AF27");

    // GUID_DEVINTERFACE_USB_DEVICE = {A5DCBF10-6530-11D2-901F-00C04FB951ED}
    public static readonly Guid GuidDevInterfaceUsbDevice = new("A5DCBF10-6530-11D2-901F-00C04FB951ED");

    [StructLayout(LayoutKind.Sequential)]
    private struct SpDeviceInterfaceData
    {
        public uint CbSize;
        public Guid InterfaceClassGuid;
        public uint Flags;
        public nuint Reserved;
    }

    [LibraryImport("setupapi.dll", SetLastError = true)]
    private static partial nint SetupDiGetClassDevsW(
        ref Guid classGuid,
        nint enumerator,
        nint hwndParent,
        uint flags);

    [LibraryImport("setupapi.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool SetupDiEnumDeviceInterfaces(
        nint deviceInfoSet,
        nint deviceInfoData,
        ref Guid interfaceClassGuid,
        uint memberIndex,
        ref SpDeviceInterfaceData deviceInterfaceData);

    [LibraryImport("setupapi.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static unsafe partial bool SetupDiGetDeviceInterfaceDetailW(
        nint deviceInfoSet,
        ref SpDeviceInterfaceData deviceInterfaceData,
        byte* deviceInterfaceDetailData,
        uint deviceInterfaceDetailDataSize,
        out uint requiredSize,
        nint deviceInfoData);

    [LibraryImport("setupapi.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool SetupDiDestroyDeviceInfoList(nint deviceInfoSet);

    public static IReadOnlyList<string> EnumerateDeviceInterfacePaths(Guid interfaceGuid)
    {
        var paths = new List<string>();
        var guid = interfaceGuid;
        nint devInfo = SetupDiGetClassDevsW(ref guid, nint.Zero, nint.Zero, DigcfPresent | DigcfDeviceInterface);
        if (devInfo == InvalidHandleValue || devInfo == nint.Zero)
        {
            return paths;
        }

        try
        {
            uint index = 0;
            while (true)
            {
                var ifaceData = new SpDeviceInterfaceData
                {
                    CbSize = (uint)Marshal.SizeOf<SpDeviceInterfaceData>()
                };

                if (!SetupDiEnumDeviceInterfaces(devInfo, nint.Zero, ref guid, index++, ref ifaceData))
                {
                    break;
                }

                unsafe
                {
                    SetupDiGetDeviceInterfaceDetailW(devInfo, ref ifaceData, null, 0, out uint reqSize, nint.Zero);
                    if (reqSize <= 8 || reqSize > 4096)
                    {
                        continue;
                    }

                    var buf = new byte[reqSize];
                    // SP_DEVICE_INTERFACE_DETAIL_DATA_W.cbSize is 8 on x64 (DWORD cbSize + WCHAR DevicePath[1] padded to 8)
                    BitConverter.GetBytes(IntPtr.Size == 8 ? 8u : 6u).CopyTo(buf, 0);

                    fixed (byte* ptr = buf)
                    {
                        if (SetupDiGetDeviceInterfaceDetailW(devInfo, ref ifaceData, ptr, reqSize, out _, nint.Zero))
                        {
                            // DevicePath starts at offset 4 as UTF-16LE null-terminated string
                            int strBytes = (int)reqSize - 4;
                            var path = System.Text.Encoding.Unicode.GetString(buf, 4, strBytes).TrimEnd('\0');
                            if (!string.IsNullOrWhiteSpace(path))
                            {
                                paths.Add(path);
                            }
                        }
                    }
                }
            }
        }
        finally
        {
            SetupDiDestroyDeviceInfoList(devInfo);
        }

        return paths;
    }
}
