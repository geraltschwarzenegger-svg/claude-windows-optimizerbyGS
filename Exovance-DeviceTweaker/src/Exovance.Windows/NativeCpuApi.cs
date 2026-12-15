using System.Runtime.InteropServices;

namespace Exovance.Windows;

public static partial class NativeCpuApi
{
    public const int RelationProcessorCore = 0;
    public const int RelationNumaNode = 1;
    public const int RelationCache = 2;
    public const int RelationProcessorPackage = 3;
    public const int RelationGroup = 4;
    public const int RelationNumaNodeExtended = 6;
    public const int RelationAll = 0xFFFF;

    [LibraryImport("kernel32.dll")]
    private static partial uint GetActiveProcessorCount(ushort groupNumber);

    public static uint ActiveProcessorCount() => GetActiveProcessorCount(ushort.MaxValue);

    private const int ErrorInsufficientBuffer = 122;

    [LibraryImport("kernel32.dll")]
    private static partial nint GetCurrentProcess();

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
            for (int attempt = 0; attempt < 3; attempt++)
            {
                if (length == 0)
                {
                    GetLogicalProcessorInformationEx(relationshipType, null, ref length);
                    if (length == 0 || Marshal.GetLastPInvokeError() != ErrorInsufficientBuffer)
                    {
                        return null;
                    }
                }

                var buffer = new byte[length];
                bool ok;
                uint actualLength = length;
                fixed (byte* ptr = buffer)
                {
                    ok = GetLogicalProcessorInformationEx(relationshipType, ptr, ref actualLength);
                }

                if (ok)
                {
                    if (actualLength < buffer.Length)
                    {
                        Array.Resize(ref buffer, (int)actualLength);
                    }
                    return buffer;
                }

                if (Marshal.GetLastPInvokeError() != ErrorInsufficientBuffer || actualLength == 0)
                {
                    return null;
                }

                length = actualLength;
            }

            return null;
        }
    }

    public static byte[]? QuerySystemCpuSetInformation(bool includeCurrentProcess = true)
    {
        nint procHandle = includeCurrentProcess ? GetCurrentProcess() : nint.Zero;
        uint length = 0;
        unsafe
        {
            for (int attempt = 0; attempt < 3; attempt++)
            {
                if (length == 0)
                {
                    GetSystemCpuSetInformation(null, 0, out length, procHandle, 0);
                    if (length == 0 || Marshal.GetLastPInvokeError() != ErrorInsufficientBuffer)
                    {
                        return null;
                    }
                }

                var buffer = new byte[length];
                bool ok;
                uint actualLength;
                fixed (byte* ptr = buffer)
                {
                    ok = GetSystemCpuSetInformation(ptr, length, out actualLength, procHandle, 0);
                }

                if (ok)
                {
                    if (actualLength < buffer.Length)
                    {
                        Array.Resize(ref buffer, (int)actualLength);
                    }
                    return buffer;
                }

                if (Marshal.GetLastPInvokeError() != ErrorInsufficientBuffer || actualLength == 0)
                {
                    return null;
                }

                length = actualLength;
            }

            return null;
        }
    }
}
