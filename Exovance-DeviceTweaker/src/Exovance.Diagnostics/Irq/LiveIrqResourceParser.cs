using Exovance.Core;
using Exovance.Windows;

namespace Exovance.Diagnostics.Irq;

public sealed record LiveIrqAllocation(
    bool IsStarted,
    bool HasMsiVectors,
    bool HasLegacyIntx,
    IReadOnlyList<int> Vectors,
    int DescriptorCount,
    string SourceNote);

/// <summary>
/// Pure parser for Windows CM_RESOURCE_LIST binary blobs stored under
/// HKLM\SYSTEM\CurrentControlSet\Enum\&lt;InstanceId&gt;\Control\AllocConfig (or PnPResourceMap).
/// Safely separates MSI/MSI-X negative/message vectors from legacy INTx lines without mislabeling rebalance transients.
/// </summary>
public static class LiveIrqResourceParser
{
    private const byte CmResourceTypeInterrupt = 2;
    private const ushort CmResourceInterruptMessage = 0x0002;

    public static LiveIrqAllocation ParseCmResourceList(ReadOnlySpan<byte> blob)
    {
        if (blob.Length < 20)
        {
            return new LiveIrqAllocation(false, false, false, Array.Empty<int>(), 0, "Empty or truncated CM_RESOURCE_LIST");
        }

        uint listCount = BitConverter.ToUInt32(blob.Slice(0, 4));
        if (listCount == 0 || listCount > 16)
        {
            return new LiveIrqAllocation(false, false, false, Array.Empty<int>(), 0, $"Invalid CM_RESOURCE_LIST count ({listCount})");
        }

        var vectors = new List<int>();
        bool hasMsi = false;
        bool hasIntx = false;
        int descriptorCount = 0;

        int offset = 4;
        for (uint listIdx = 0; listIdx < listCount; listIdx++)
        {
            // CM_FULL_RESOURCE_DESCRIPTOR header:
            // InterfaceType(4) + BusNumber(4) + PartialResourceList.Version(2) + Revision(2) + Count(4) = 16 bytes
            if (offset + 16 > blob.Length)
            {
                break;
            }

            uint partialCount = BitConverter.ToUInt32(blob.Slice(offset + 12, 4));
            offset += 16;

            if (partialCount > 4096)
            {
                break;
            }

            for (uint i = 0; i < partialCount; i++)
            {
                // CM_PARTIAL_RESOURCE_DESCRIPTOR on x64 is 20 bytes:
                // Type(1) + ShareDisposition(1) + Flags(2) + Union(16)
                if (offset + 20 > blob.Length)
                {
                    break;
                }

                byte type = blob[offset];
                ushort flags = BitConverter.ToUInt16(blob.Slice(offset + 2, 2));

                if (type == CmResourceTypeInterrupt)
                {
                    descriptorCount++;
                    bool isMessage = (flags & CmResourceInterruptMessage) != 0;

                    if (isMessage)
                    {
                        hasMsi = true;
                        // CM_PARTIAL_RESOURCE_DESCRIPTOR.u.MessageInterrupt.Translated:
                        // Level(2) + MessageCount(2) + Vector(4) + Affinity(8) OR Raw: MessageCount(2)+Reserved(2)+Vector(4)
                        ushort msgCount = BitConverter.ToUInt16(blob.Slice(offset + 6, 2));
                        int baseVec = BitConverter.ToInt32(blob.Slice(offset + 8, 4));
                        int count = Math.Clamp((int)msgCount, 1, 64);
                        for (int m = 0; m < count; m++)
                        {
                            vectors.Add(baseVec - m);
                        }
                    }
                    else
                    {
                        hasIntx = true;
                        // Interrupt.Level(4) + Interrupt.Vector(4) + Affinity(8)
                        int vec = BitConverter.ToInt32(blob.Slice(offset + 8, 4));
                        vectors.Add(vec);
                    }
                }

                offset += 20;
            }
        }

        return new LiveIrqAllocation(
            IsStarted: descriptorCount > 0,
            HasMsiVectors: hasMsi,
            HasLegacyIntx: hasIntx,
            Vectors: vectors,
            DescriptorCount: descriptorCount,
            SourceNote: descriptorCount > 0
                ? $"Parsed {descriptorCount} interrupt descriptor(s) ({vectors.Count} vector(s))"
                : "No interrupt descriptors found in resource list");
    }

    public static LiveIrqAllocation ReadForDevice(string deviceInstanceId)
    {
        if (string.IsNullOrWhiteSpace(deviceInstanceId))
        {
            return new LiveIrqAllocation(false, false, false, Array.Empty<int>(), 0, "Empty instance ID");
        }

        // Try AllocConfig under Control subkey (populated by PnP manager for running devices)
        var allocKey = $@"SYSTEM\CurrentControlSet\Enum\{deviceInstanceId}\Control";
        var allocVal = WindowsRegistryStateStore.ReadHklmValue(allocKey, "AllocConfig");
        if (allocVal.Kind == StateValueKind.Binary && allocVal.BinaryValue is { Length: >= 20 })
        {
            return ParseCmResourceList(allocVal.BinaryValue);
        }

        return new LiveIrqAllocation(false, false, false, Array.Empty<int>(), 0, "AllocConfig unavailable (device idle or non-elevated)");
    }
}
