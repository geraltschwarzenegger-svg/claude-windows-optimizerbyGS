using System.Text;

namespace Exovance.Diagnostics.Network;

public static class PeImportInspector
{
    /// <summary>
    /// Reads imported DLL names from a PE32 or PE32+ native driver binary (.sys) in pure safe C#.
    /// Accurately detects netadaptercx.sys (including modded Realtek drivers) without relying on filenames.
    /// </summary>
    public static IReadOnlyList<string> ReadImportedDllNames(ReadOnlySpan<byte> peBytes)
    {
        var imports = new List<string>();
        if (peBytes.Length < 64 || peBytes[0] != (byte)'M' || peBytes[1] != (byte)'Z')
        {
            return imports;
        }

        int peOffset = BitConverter.ToInt32(peBytes.Slice(0x3C, 4));
        if (peOffset < 0 || peOffset + 24 > peBytes.Length)
        {
            return imports;
        }

        if (peBytes[peOffset] != (byte)'P' || peBytes[peOffset + 1] != (byte)'E' ||
            peBytes[peOffset + 2] != 0 || peBytes[peOffset + 3] != 0)
        {
            return imports;
        }

        int coffOffset = peOffset + 4;
        ushort numSections = BitConverter.ToUInt16(peBytes.Slice(coffOffset + 2, 2));
        ushort optHeaderSize = BitConverter.ToUInt16(peBytes.Slice(coffOffset + 16, 2));
        int optOffset = coffOffset + 20;

        if (optOffset + optHeaderSize > peBytes.Length || optHeaderSize < 96)
        {
            return imports;
        }

        ushort magic = BitConverter.ToUInt16(peBytes.Slice(optOffset, 2));
        int dataDirOffset = magic switch
        {
            0x10B => optOffset + 96,  // PE32
            0x20B => optOffset + 112, // PE32+
            _ => -1
        };

        // Import Directory is DataDirectory[1] (offset + 8 from DataDirectory[0])
        if (dataDirOffset < 0 || dataDirOffset + 16 > peBytes.Length)
        {
            return imports;
        }

        uint importRva = BitConverter.ToUInt32(peBytes.Slice(dataDirOffset + 8, 4));
        uint importSize = BitConverter.ToUInt32(peBytes.Slice(dataDirOffset + 12, 4));
        if (importRva == 0 || importSize == 0)
        {
            return imports;
        }

        int sectionTableOffset = optOffset + optHeaderSize;
        var sections = new List<(uint VirtualAddress, uint VirtualSize, uint RawPtr, uint RawSize)>(numSections);
        for (int i = 0; i < numSections; i++)
        {
            int secOff = sectionTableOffset + (i * 40);
            if (secOff + 40 > peBytes.Length)
            {
                break;
            }

            uint vsize = BitConverter.ToUInt32(peBytes.Slice(secOff + 8, 4));
            uint vaddr = BitConverter.ToUInt32(peBytes.Slice(secOff + 12, 4));
            uint rsize = BitConverter.ToUInt32(peBytes.Slice(secOff + 16, 4));
            uint rptr = BitConverter.ToUInt32(peBytes.Slice(secOff + 20, 4));
            sections.Add((vaddr, Math.Max(vsize, rsize), rptr, rsize));
        }

        int importFileOffset = RvaToFileOffset(importRva, sections);
        if (importFileOffset < 0)
        {
            return imports;
        }

        // Walk IMAGE_IMPORT_DESCRIPTOR entries (20 bytes each; null-terminated)
        for (int pos = importFileOffset; pos + 20 <= peBytes.Length; pos += 20)
        {
            uint nameRva = BitConverter.ToUInt32(peBytes.Slice(pos + 12, 4));
            uint firstThunk = BitConverter.ToUInt32(peBytes.Slice(pos + 16, 4));
            if (nameRva == 0 && firstThunk == 0)
            {
                break;
            }

            if (nameRva == 0)
            {
                continue;
            }

            int nameOff = RvaToFileOffset(nameRva, sections);
            if (nameOff < 0 || nameOff >= peBytes.Length)
            {
                continue;
            }

            int end = nameOff;
            while (end < peBytes.Length && peBytes[end] != 0 && end - nameOff < 260)
            {
                end++;
            }

            if (end > nameOff)
            {
                imports.Add(Encoding.ASCII.GetString(peBytes.Slice(nameOff, end - nameOff)));
            }
        }

        return imports;
    }

    public static IReadOnlyList<string> ReadImportedDllNamesFromFile(string sysFilePath)
    {
        if (string.IsNullOrWhiteSpace(sysFilePath) || !File.Exists(sysFilePath))
        {
            return Array.Empty<string>();
        }

        try
        {
            var bytes = File.ReadAllBytes(sysFilePath);
            return ReadImportedDllNames(bytes);
        }
        catch
        {
            return Array.Empty<string>();
        }
    }

    private static int RvaToFileOffset(uint rva, List<(uint VirtualAddress, uint VirtualSize, uint RawPtr, uint RawSize)> sections)
    {
        foreach (var sec in sections)
        {
            if (rva >= sec.VirtualAddress && rva < sec.VirtualAddress + sec.VirtualSize)
            {
                long offset = sec.RawPtr + (rva - sec.VirtualAddress);
                return offset is >= 0 and <= int.MaxValue ? (int)offset : -1;
            }
        }

        return -1;
    }
}
