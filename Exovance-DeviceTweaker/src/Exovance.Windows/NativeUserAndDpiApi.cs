using System.Runtime.InteropServices;

namespace Exovance.Windows;

[StructLayout(LayoutKind.Sequential)]
public struct RawInputDevice
{
    public ushort UsagePage;
    public ushort Usage;
    public uint Flags;
    public nint TargetHwnd;
}

[StructLayout(LayoutKind.Sequential)]
public struct RawInputHeader
{
    public uint Type;
    public uint Size;
    public nint Device;
    public nuint WParam;
}

[StructLayout(LayoutKind.Explicit)]
public struct RawMouse
{
    [FieldOffset(0)] public ushort Flags;
    [FieldOffset(4)] public uint Buttons;
    [FieldOffset(4)] public ushort ButtonFlags;
    [FieldOffset(6)] public ushort ButtonData;
    [FieldOffset(8)] public uint RawButtons;
    [FieldOffset(12)] public int LastX;
    [FieldOffset(16)] public int LastY;
    [FieldOffset(20)] public uint ExtraInformation;
}

public static partial class NativeUserAndDpiApi
{
    public const ushort HidUsagePageGeneric = 0x01;
    public const ushort HidUsageGenericMouse = 0x02;
    public const uint RidevInputSink = 0x00000100;
    public const uint RidevRemove = 0x00000001;
    public const uint RimTypeMouse = 0;
    public const uint RidiDeviceName = 0x20000007;
    public const uint WmInput = 0x00FF;
    public const uint WmDeviceChange = 0x0219;
    public const uint PmRemove = 0x0001;
    public static readonly nint HwndMessage = new(-3);

    private const uint GrGdiObjects = 0;
    private const uint GrUserObjects = 1;

    [StructLayout(LayoutKind.Sequential)]
    public struct NativeMsg
    {
        public nint Hwnd;
        public uint Message;
        public nuint WParam;
        public nint LParam;
        public uint Time;
        public int PtX;
        public int PtY;
    }

    [LibraryImport("user32.dll", SetLastError = true, StringMarshalling = StringMarshalling.Utf16)]
    private static partial nint CreateWindowExW(
        uint dwExStyle,
        string lpClassName,
        string lpWindowName,
        uint dwStyle,
        int x,
        int y,
        int nWidth,
        int nHeight,
        nint hWndParent,
        nint hMenu,
        nint hInstance,
        nint lpParam);

    [LibraryImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool DestroyWindow(nint hWnd);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool PeekMessageW(
        out NativeMsg lpMsg,
        nint hWnd,
        uint wMsgFilterMin,
        uint wMsgFilterMax,
        uint wRemoveMsg);

    [LibraryImport("user32.dll")]
    private static partial nint DispatchMessageW(ref NativeMsg lpMsg);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool TranslateMessage(ref NativeMsg lpMsg);

    public static nint CreateMessageOnlyWindow(string windowName)
    {
        // "STATIC" built-in system class works cleanly as an HWND_MESSAGE sink without RegisterClassExW overhead
        return CreateWindowExW(0, "STATIC", windowName, 0, 0, 0, 0, 0, HwndMessage, nint.Zero, nint.Zero, nint.Zero);
    }

    public static void DestroyMessageOnlyWindow(nint hwnd)
    {
        if (hwnd != nint.Zero)
        {
            DestroyWindow(hwnd);
        }
    }

    public static void PumpPendingMessages(nint hwnd)
    {
        // GetRawInputBuffer consumes WM_INPUT itself. PM_REMOVE over the whole
        // message range would discard the queued mouse events before that read.
        DispatchRange(hwnd, 0, WmInput - 1);
        DispatchRange(hwnd, WmInput + 1, 0xFFFF);

        static void DispatchRange(nint hwnd, uint first, uint last)
        {
            while (PeekMessageW(out var msg, hwnd, first, last, PmRemove))
            {
                TranslateMessage(ref msg);
                DispatchMessageW(ref msg);
            }
        }
    }

    // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 = (DPI_AWARENESS_CONTEXT)-4
    private static readonly nint DpiAwarenessContextPerMonitorAwareV2 = new(-4);

    [LibraryImport("user32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool RegisterRawInputDevices(
        [In] RawInputDevice[] pRawInputDevices,
        uint uiNumDevices,
        uint cbSize);

    [LibraryImport("user32.dll", SetLastError = true)]
    private static unsafe partial uint GetRawInputBuffer(
        byte* pData,
        ref uint pcbSize,
        uint cbSizeHeader);

    [LibraryImport("user32.dll", SetLastError = true, StringMarshalling = StringMarshalling.Utf16)]
    private static unsafe partial uint GetRawInputDeviceInfoW(
        nint hDevice,
        uint uiCommand,
        char* pData,
        ref uint pcbSize);

    [LibraryImport("kernel32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool QueryPerformanceCounter(out long lpPerformanceCount);

    [LibraryImport("kernel32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool QueryPerformanceFrequency(out long lpFrequency);

    [LibraryImport("user32.dll")]
    private static partial nint GetWindowDpiAwarenessContext(nint hwnd);

    [LibraryImport("user32.dll")]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static partial bool AreDpiAwarenessContextsEqual(nint dpiContextA, nint dpiContextB);

    [LibraryImport("user32.dll")]
    private static partial uint GetGuiResources(nint hProcess, uint uiFlags);

    [LibraryImport("kernel32.dll")]
    private static partial nint GetCurrentProcess();

    public static bool RegisterMouseInputSink(nint targetHwnd, bool remove = false)
    {
        var devices = new[]
        {
            new RawInputDevice
            {
                UsagePage = HidUsagePageGeneric,
                Usage = HidUsageGenericMouse,
                Flags = remove ? RidevRemove : RidevInputSink,
                TargetHwnd = remove ? nint.Zero : targetHwnd
            }
        };
        return RegisterRawInputDevices(devices, 1, (uint)Marshal.SizeOf<RawInputDevice>());
    }

    public static uint ReadRawInputBuffer(byte[] buffer, out uint bytesWritten)
    {
        ArgumentNullException.ThrowIfNull(buffer);
        uint size = (uint)buffer.Length;
        unsafe
        {
            fixed (byte* ptr = buffer)
            {
                var count = GetRawInputBuffer(ptr, ref size, (uint)Marshal.SizeOf<RawInputHeader>());
                bytesWritten = size;
                return count;
            }
        }
    }

    public static long GetPerformanceCounter()
    {
        QueryPerformanceCounter(out long count);
        return count;
    }

    public static long GetPerformanceFrequency()
    {
        QueryPerformanceFrequency(out long freq);
        return freq;
    }

    public static bool IsWindowPerMonitorV2(nint hwnd)
    {
        if (hwnd == nint.Zero)
        {
            return false;
        }

        var ctx = GetWindowDpiAwarenessContext(hwnd);
        return AreDpiAwarenessContextsEqual(ctx, DpiAwarenessContextPerMonitorAwareV2);
    }

    public static (uint GdiObjects, uint UserObjects) GetCurrentProcessHandleCounts()
    {
        var proc = GetCurrentProcess();
        return (GetGuiResources(proc, GrGdiObjects), GetGuiResources(proc, GrUserObjects));
    }

    public static string? TryGetRawInputDeviceName(nint hDevice)
    {
        if (hDevice == nint.Zero)
        {
            return null;
        }

        uint charCount = 0;
        unsafe
        {
            var r = GetRawInputDeviceInfoW(hDevice, RidiDeviceName, null, ref charCount);
            if (r == uint.MaxValue || charCount == 0)
            {
                return null;
            }

            var buf = new char[charCount];
            fixed (char* ptr = buf)
            {
                var r2 = GetRawInputDeviceInfoW(hDevice, RidiDeviceName, ptr, ref charCount);
                if (r2 == uint.MaxValue)
                {
                    return null;
                }

                return new string(ptr).TrimEnd('\0');
            }
        }
    }
}
