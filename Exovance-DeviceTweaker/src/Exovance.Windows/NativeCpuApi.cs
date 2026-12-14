using System.Runtime.InteropServices;

namespace Exovance.Windows;

public static partial class NativeCpuApi
{
    public const int RelationProcessorCore = 0;
    public const int RelationNumaNode = 1;
    public const int RelationCache = 2;
    public const int RelationProcessorPackage = 3;
    public const int RelationGroup = 4;
    public const int RelationAll = 0xFFFF;

    private const int ErrorInsufficientBuffer = 122;

    [LibraryImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static unsafe partial bool GetLogicalProcessorInformationEx(
        int relationshipType,
        byte* buffer,
        ref uint returnedLength);

    [LibraryImport("kernel32.dll", SetLastError = true)]
    [return: MarshalAs(UnmanagedType.Bool)]
    private static unsafe partial bool GetSystemCpuSetInformation(
        byte* information,
        uint bufferLength,
        out uint returnedLength,
        nint process,
        uint flags);

    public static byte[]? QueryLogicalProcessorInfo(int relationshipType)
    {
        uint length = 0;
        unsafe
        {
            GetLogicalProcessorInformationEx(relationshipType, null, ref length);
            if (length == 0 || Marshal.GetLastPInvokeError() != ErrorInsufficientBuffer)
            {
                return null;
            }

            var buffer = new byte[length];
            fixed (byte* ptr = buffer)
            {
                if (!GetLogicalProcessorInformationEx(relationshipType, ptr, ref length))
                {
                    return null;
                }
            }

            if (length < buffer.Length)
            {
                Array.Resize(ref buffer, (int)length);
            }

            return buffer;
        }
    }

    public static byte[]? QuerySystemCpuSetInformation()
    {
        unsafe
        {
            GetSystemCpuSetInformation(null, 0, out uint length, nint.Zero, 0);
            if (length == 0 || Marshal.GetLastPInvokeError() != ErrorInsufficientBuffer)
            {
                return null;
            }

            var buffer = new byte[length];
            fixed (byte* ptr = buffer)
            {
                if (!GetSystemCpuSetInformation(ptr, length, out uint actualLength, nint.Zero, 0))
                {
                    return null;
                }

                if (actualLength < buffer.Length)
                {
                    Array.Resize(ref buffer, (int)actualLength);
                }
            }

            return buffer;
        }
    }
}
