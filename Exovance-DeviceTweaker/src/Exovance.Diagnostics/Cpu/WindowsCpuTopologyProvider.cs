using System.Diagnostics.Eventing.Reader;
using System.Runtime.InteropServices;
using Exovance.Core;
using Exovance.Windows;
using Microsoft.Win32;

namespace Exovance.Diagnostics.Cpu;

public sealed class WindowsCpuTopologyProvider : ICpuTopologyProvider
{
    public CpuTopologySnapshot Inspect() => InspectTopology(includeRatings: true);

    public static CpuTopologySnapshot InspectTopology(bool includeRatings = false)
    {
        var (vendor, brand) = ReadCpuVendorAndBrand();
        var cppcRatings = includeRatings ? ReadSystemCppcEvents() : null;

        var relAll = NativeCpuApi.QueryLogicalProcessorInfo(NativeCpuApi.RelationAll);
        var relNumaEx = NativeCpuApi.QueryLogicalProcessorInfo(NativeCpuApi.RelationNumaNodeExtended);
        var cpuSetBytes = NativeCpuApi.QuerySystemCpuSetInformation(includeCurrentProcess: true);

        var descriptors = ParseNativeTopology(relAll, relNumaEx, cpuSetBytes, out string source, out bool verified);
        if (descriptors.Count == 0)
        {
            // Safe fallback if native APIs fail in restricted sandbox (partition >64 across groups)
            int count = Math.Max(1, Environment.ProcessorCount);
            for (int i = 0; i < count; i++)
            {
                descriptors.Add(new RawLogicalCpuDescriptor(i / 64, i % 64, i, 0, -1, 0, 0));
            }
            source = "Environment.ProcessorCount fallback";
        }

        return CpuTopologyBuilder.Build(vendor, brand, descriptors, cppcRatings, source) with
        {
            CpuSetTopologyVerified = verified && RuntimeInformation.ProcessArchitecture == Architecture.X64 &&
                OperatingSystem.IsWindowsVersionAtLeast(10, 0, 19041) &&
                NativeCpuApi.ActiveProcessorCount() == descriptors.Count
        };
    }

    private static List<RawLogicalCpuDescriptor> ParseNativeTopology(
        byte[]? relationAllBuffer,
        byte[]? numaExBuffer,
        byte[]? cpuSetBuffer,
        out string source, out bool verified)
    {
        verified = false;
        var coresByCpu = new Dictionary<(int Group, int Index), (int PhysCoreId, byte EffClass)>();
        var l3ByCpu = new Dictionary<(int Group, int Index), (int DomainId, long CacheBytes)>();
        var numaByCpu = new Dictionary<(int Group, int Index), int>();

        // 1. Parse GetLogicalProcessorInformationEx(RelationAll) for exact physical core, L3 domain & size, NUMA
        if (relationAllBuffer is not null && relationAllBuffer.Length > 0)
        {
            int offset = 0;
            int nextPhysCoreId = 0;
            int nextL3DomainId = 0;

            while (offset + 8 <= relationAllBuffer.Length)
            {
                int relationship = BitConverter.ToInt32(relationAllBuffer, offset);
                int size = BitConverter.ToInt32(relationAllBuffer, offset + 4);
                if (size <= 0 || offset + size > relationAllBuffer.Length)
                {
                    break;
                }

                if (relationship == NativeCpuApi.RelationProcessorCore && size >= 48)
                {
                    byte effClass = relationAllBuffer[offset + 9];
                    ushort groupCount = BitConverter.ToUInt16(relationAllBuffer, offset + 30);
                    int groupOffset = offset + 32;
                    int physId = nextPhysCoreId++;

                    for (int g = 0; g < groupCount && groupOffset + 16 <= offset + size; g++)
                    {
                        ulong mask = BitConverter.ToUInt64(relationAllBuffer, groupOffset);
                        ushort group = BitConverter.ToUInt16(relationAllBuffer, groupOffset + 8);
                        foreach (int bit in EnumerateBits(mask))
                        {
                            coresByCpu[(group, bit)] = (physId, effClass);
                        }
                        groupOffset += 16;
                    }
                }
                else if (relationship == NativeCpuApi.RelationCache && size >= 56)
                {
                    byte level = relationAllBuffer[offset + 8];
                    uint cacheSize = BitConverter.ToUInt32(relationAllBuffer, offset + 12);
                    int cacheType = BitConverter.ToInt32(relationAllBuffer, offset + 16);
                    // CacheUnified = 0 (L3 caches are unified)
                    if (level == 3 && cacheType == 0)
                    {
                        int domainId = nextL3DomainId++;
                        // GROUP_AFFINITY starts at offset + 32 (after Level, Associativity, LineSize, CacheSize, Type, Reserved[18])
                        // On x64: Relation(4)+Size(4)+Level(1)+Assoc(1)+LineSize(2)+CacheSize(4)+Type(4)+Reserved(18)+GroupCount(2)=40? Let's use exact layout:
                        // SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX header = 8 bytes
                        // CACHE_RELATIONSHIP: Level(1) + Assoc(1) + LineSize(2) + CacheSize(4) + Type(4) + Reserved(18) + GroupCount(2) = 32 bytes -> GroupMask at offset + 40!
                        ushort groupCount = BitConverter.ToUInt16(relationAllBuffer, offset + 38);
                        if (groupCount == 0)
                        {
                            groupCount = 1;
                        }

                        int groupOffset = offset + 40;
                        for (int g = 0; g < groupCount && groupOffset + 16 <= offset + size; g++)
                        {
                            ulong mask = BitConverter.ToUInt64(relationAllBuffer, groupOffset);
                            ushort group = BitConverter.ToUInt16(relationAllBuffer, groupOffset + 8);
                            foreach (int bit in EnumerateBits(mask))
                            {
                                l3ByCpu[(group, bit)] = (domainId, cacheSize);
                            }
                            groupOffset += 16;
                        }
                    }
                }
                else if (relationship == NativeCpuApi.RelationNumaNode && size >= 48)
                {
                    int nodeNumber = BitConverter.ToInt32(relationAllBuffer, offset + 8);
                    // NUMA_NODE_RELATIONSHIP: NodeNumber(4) + Reserved(18) + GroupCount(2) = 24 bytes -> GroupMask at offset + 32
                    ushort groupCount = BitConverter.ToUInt16(relationAllBuffer, offset + 30);
                    if (groupCount == 0)
                    {
                        groupCount = 1;
                    }

                    int groupOffset = offset + 32;
                    for (int g = 0; g < groupCount && groupOffset + 16 <= offset + size; g++)
                    {
                        ulong mask = BitConverter.ToUInt64(relationAllBuffer, groupOffset);
                        ushort group = BitConverter.ToUInt16(relationAllBuffer, groupOffset + 8);
                        foreach (int bit in EnumerateBits(mask))
                        {
                            numaByCpu[(group, bit)] = nodeNumber;
                        }
                        groupOffset += 16;
                    }
                }

                offset += size;
            }
        }

        // 1b. Augment NUMA mapping with RelationNumaNodeEx for multi-group (>64T) NUMA nodes
        if (numaExBuffer is not null && numaExBuffer.Length >= 48)
        {
            int offset = 0;
            while (offset + 8 <= numaExBuffer.Length)
            {
                int relationship = BitConverter.ToInt32(numaExBuffer, offset);
                int size = BitConverter.ToInt32(numaExBuffer, offset + 4);
                if (size <= 0 || offset + size > numaExBuffer.Length) break;

                if (relationship == NativeCpuApi.RelationNumaNode && size >= 48)
                {
                    int nodeNumber = BitConverter.ToInt32(numaExBuffer, offset + 8);
                    ushort groupCount = BitConverter.ToUInt16(numaExBuffer, offset + 30);
                    if (groupCount == 0) groupCount = 1;
                    int groupOffset = offset + 32;
                    for (int g = 0; g < groupCount && groupOffset + 16 <= offset + size; g++)
                    {
                        ulong mask = BitConverter.ToUInt64(numaExBuffer, groupOffset);
                        ushort group = BitConverter.ToUInt16(numaExBuffer, groupOffset + 8);
                        foreach (int bit in EnumerateBits(mask))
                        {
                            numaByCpu[(group, bit)] = nodeNumber;
                        }
                        groupOffset += 16;
                    }
                }

                offset += size;
            }
        }

        // 2. Augment/cross-check with GetSystemCpuSetInformation (Primary on Win10/11 for CpuSetId, AllFlags, EfficiencyClass & SchedulingClass)
        var result = new List<RawLogicalCpuDescriptor>();
        if (cpuSetBuffer is not null && cpuSetBuffer.Length >= 32)
        {
            int offset = 0;
            bool hasRelationCacheL3 = l3ByCpu.Count > 0;
            var fallbackL3Ids = new Dictionary<(int Group, byte LlcIndex), int>();
            int nextFallbackL3 = 0;

            while (offset + 32 <= cpuSetBuffer.Length)
            {
                int size = BitConverter.ToInt32(cpuSetBuffer, offset);
                int type = BitConverter.ToInt32(cpuSetBuffer, offset + 4);
                if (size < 8 || size > cpuSetBuffer.Length - offset || (type == 0 && size < 32))
                {
                    break;
                }

                if (type == 0) // CpuSetInformation
                {
                    // SYSTEM_CPU_SET_INFORMATION layout (32 bytes):
                    // Size(0..3), Type(4..7), Id(8..11), Group(12..13), LogicalProcessorIndex(14),
                    // CoreIndex(15), LastLevelCacheIndex(16), NumaNodeIndex(17), EfficiencyClass(18),
                    // AllFlags(19), SchedulingClass(20), AllocationTag(24..31)
                    uint cpuSetId = BitConverter.ToUInt32(cpuSetBuffer, offset + 8);
                    ushort group = BitConverter.ToUInt16(cpuSetBuffer, offset + 12);
                    byte logicalIndex = cpuSetBuffer[offset + 14];
                    byte coreIndex = cpuSetBuffer[offset + 15];
                    byte llcIndex = cpuSetBuffer[offset + 16];
                    byte numaIndex = cpuSetBuffer[offset + 17];
                    byte effClass = cpuSetBuffer[offset + 18];
                    var flags = (CpuSetState)cpuSetBuffer[offset + 19];
                    byte schedClass = cpuSetBuffer[offset + 20];
                    ulong allocTag = BitConverter.ToUInt64(cpuSetBuffer, offset + 24);

                    var key = ((int)group, (int)logicalIndex);
                    int physId = coresByCpu.TryGetValue(key, out var coreMeta)
                        ? coreMeta.PhysCoreId
                        : ((group << 8) | coreIndex);
                    byte finalEff = effClass != 0 ? effClass : coreMeta.EffClass;

                    int l3Domain;
                    long l3Bytes;
                    if (l3ByCpu.TryGetValue(key, out var l3Meta))
                    {
                        l3Domain = l3Meta.DomainId;
                        l3Bytes = l3Meta.CacheBytes;
                    }
                    else if (hasRelationCacheL3)
                    {
                        // RelationCache succeeded for L3, so absence here means off-ring core with no L3 (e.g. LP-E).
                        l3Domain = -1;
                        l3Bytes = 0L;
                    }
                    else
                    {
                        // Only GetSystemCpuSetInformation succeeded: keep L3 domain group-scoped so multi-group CCDs never merge.
                        if (!fallbackL3Ids.TryGetValue((group, llcIndex), out l3Domain))
                        {
                            l3Domain = nextFallbackL3++;
                            fallbackL3Ids[(group, llcIndex)] = l3Domain;
                        }
                        l3Bytes = 0L;
                    }

                    int numa = numaByCpu.TryGetValue(key, out int numaNode) ? numaNode : numaIndex;

                    result.Add(new RawLogicalCpuDescriptor(
                        group, logicalIndex, physId, finalEff, l3Domain, l3Bytes, numa,
                        cpuSetId, flags, schedClass, allocTag));
                }

                offset += size;
            }

            var keys = result.Select(c => (c.Group, c.IndexInGroup)).ToHashSet();
            bool complete = offset == cpuSetBuffer.Length && keys.Count == result.Count &&
                result.Select(c => c.CpuSetId).Distinct().Count() == result.Count;
            verified = complete && keys.SetEquals(coresByCpu.Keys);
            // Never replace a complete RelationAll list with a partial CPU set buffer.
            if (!complete || (!verified && coresByCpu.Count > 0)) result.Clear();
        }

        if (result.Count > 0)
        {
            source = verified ? "GetSystemCpuSetInformation + GetLogicalProcessorInformationEx" : "GetSystemCpuSetInformation";
            return result;
        }

        // Fallback strictly to RelationAll
        foreach (var (key, coreMeta) in coresByCpu.OrderBy(k => k.Key.Group).ThenBy(k => k.Key.Index))
        {
            var (l3Domain, l3Bytes) = l3ByCpu.TryGetValue(key, out var l3Meta) ? l3Meta : (-1, 0L);
            int numa = numaByCpu.TryGetValue(key, out int numaNode) ? numaNode : 0;
            result.Add(new RawLogicalCpuDescriptor(key.Group, key.Index, coreMeta.PhysCoreId, coreMeta.EffClass, l3Domain, l3Bytes, numa));
        }

        source = "GetLogicalProcessorInformationEx";
        return result;
    }

    private static IEnumerable<int> EnumerateBits(ulong mask)
    {
        for (int bit = 0; bit < 64; bit++)
        {
            if ((mask & (1UL << bit)) != 0)
            {
                yield return bit;
            }
        }
    }

    private static (CpuVendor Vendor, string Brand) ReadCpuVendorAndBrand()
    {
        try
        {
            using var key = Registry.LocalMachine.OpenSubKey(@"HARDWARE\DESCRIPTION\System\CentralProcessor\0");
            var vendorStr = key?.GetValue("VendorIdentifier")?.ToString() ?? string.Empty;
            var brandStr = key?.GetValue("ProcessorNameString")?.ToString() ?? "Unknown CPU";

            var vendor = vendorStr.Contains("Intel", StringComparison.OrdinalIgnoreCase)
                ? CpuVendor.Intel
                : vendorStr.Contains("AMD", StringComparison.OrdinalIgnoreCase)
                    ? CpuVendor.Amd
                    : CpuVendor.Unknown;

            return (vendor, brandStr.Trim());
        }
        catch
        {
            return (CpuVendor.Unknown, "Unknown CPU");
        }
    }

    private static IReadOnlyDictionary<(int Group, int Number), CppcRatingRecord> ReadSystemCppcEvents()
    {
        var xmlList = new List<string>();
        try
        {
            var query = new EventLogQuery(
                "System",
                PathType.LogName,
                "*[System[Provider[@Name='Microsoft-Windows-Kernel-Processor-Power'] and EventID=55]]")
            {
                ReverseDirection = true
            };

            using var reader = new EventLogReader(query);
            int maxRead = Math.Max(256, Environment.ProcessorCount * 2);
            while (maxRead-- > 0)
            {
                using var evt = reader.ReadEvent();
                if (evt is null)
                {
                    break;
                }

                xmlList.Add(evt.ToXml());
            }
        }
        catch
        {
            // Event log may be unavailable or restricted in non-elevated/sandbox environments.
        }

        return CppcEventParser.ParseEventXmlRecords(xmlList, newestFirst: true);
    }
}
