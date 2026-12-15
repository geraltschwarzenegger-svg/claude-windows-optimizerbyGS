using System.Runtime.InteropServices;
using System.Text;

namespace Exovance.Windows;

public readonly record struct KernelModuleRange(ulong BaseAddress, ulong Size, string FileName);

/// <summary>
/// Pure user-mode read-only query of loaded kernel module address ranges via NtQuerySystemInformation(SystemModuleInformation=11).
/// Used to pre-seed ETW ISR/DPC driver attribution so cold-start interrupts are not misclassified as Unknown.
/// </summary>
public static partial class NativeKernelModules
{
    private const int SystemModuleInformation = 11;
    private const uint StatusInfoLengthMismatch = 0xC0000004;

    [LibraryImport("ntdll.dll")]
    private static unsafe partial uint NtQuerySystemInformation(
        int systemInformationClass,
        byte* systemInformation,
        uint systemInformationLength,
        out uint returnLength);

    public static IReadOnlyList<KernelModuleRange> EnumerateLoadedDrivers()
    {
        if (!Environment.Is64BitProcess)
        {
            return Array.Empty<KernelModuleRange>();
        }

        try
        {
            uint size = 64 * 1024;
            byte[]? buffer = null;
            unsafe
            {
                for (int attempt = 0; attempt < 4; attempt++)
                {
                    buffer = new byte[size];
                    uint status;
                    uint needed;
                    fixed (byte* ptr = buffer)
                    {
                        status = NtQuerySystemInformation(SystemModuleInformation, ptr, size, out needed);
                    }

                    if (status == 0)
                    {
                        break;
                    }

                    if (status == StatusInfoLengthMismatch && needed <= 16 * 1024 * 1024)
                    {
                        uint nextSize = Math.Max(needed + 4096, size * 2);
                        if (nextSize <= size || nextSize > 16 * 1024 * 1024)
                        {
                            return Array.Empty<KernelModuleRange>();
                        }
                        size = nextSize;
                        buffer = null;
                        continue;
                    }

                    return Array.Empty<KernelModuleRange>();
                }
            }

            if (buffer is null || buffer.Length < 8)
            {
                return Array.Empty<KernelModuleRange>();
            }

            // On x64: RTL_PROCESS_MODULES { ULONG NumberOfModules; ULONG Pad; RTL_PROCESS_MODULE_INFORMATION Modules[]; }
            // Each RTL_PROCESS_MODULE_INFORMATION on x64 is 296 bytes:
            //   0..7: Section (HANDLE), 8..15: MappedBase, 16..23: ImageBase, 24..27: ImageSize,
            //   28..31: Flags, 32..33: LoadOrderIndex, 34..35: InitOrderIndex, 36..37: LoadCount,
            //   38..39: OffsetToFileName, 40..295: FullPathName[256]
            const int entrySize = 296;
            const int headerSize = 8;
            uint count = BitConverter.ToUInt32(buffer, 0);
            int maxPossible = (buffer.Length - headerSize) / entrySize;
            int actualCount = (int)Math.Min(count, (uint)Math.Max(0, maxPossible));
            var result = new List<KernelModuleRange>(actualCount);

            for (int i = 0; i < actualCount; i++)
            {
                int off = headerSize + (i * entrySize);
                ulong imageBase = BitConverter.ToUInt64(buffer, off + 16);
                uint imageSize = BitConverter.ToUInt32(buffer, off + 24);
                ushort nameOffset = BitConverter.ToUInt16(buffer, off + 38);
                if (imageBase <= long.MaxValue || imageSize == 0)
                {
                    continue;
                }

                var pathSpan = buffer.AsSpan(off + 40, 256);
                int nul = pathSpan.IndexOf((byte)0);
                if (nul >= 0) pathSpan = pathSpan[..nul];
                if (pathSpan.IsEmpty) continue;

                string full = Encoding.ASCII.GetString(pathSpan);
                string fileName = nameOffset < full.Length
                    ? full[nameOffset..]
                    : Path.GetFileName(full);
                fileName = string.IsNullOrWhiteSpace(fileName) ? "Unknown" : Path.GetFileName(fileName);
                if (string.IsNullOrWhiteSpace(fileName)) fileName = "Unknown";

                result.Add(new KernelModuleRange(imageBase, imageSize, fileName));
            }

            return result;
        }
        catch
        {
            return Array.Empty<KernelModuleRange>();
        }
    }
}
