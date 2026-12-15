using Exovance.Windows;

namespace Exovance.Diagnostics.Irq;

public sealed record LiveIrqAllocation(
    bool IsStarted,
    bool HasMsiVectors,
    bool HasLegacyIntx,
    IReadOnlyList<int> Vectors,
    int DescriptorCount,
    string SourceNote)
{
    // PnP descriptors describe the allocation, not the PCI control register.
    public string Evidence => !IsStarted || HasLegacyIntx == HasMsiVectors ? "IRQ ?"
        : HasLegacyIntx ? "INTx"
        : DescriptorCount > 1 ? "MSI-X (PnP)"
        : Vectors.Count > 1 ? "MSI (PnP)"
        : "MSI / MSI-X (PnP)";
}

/// <summary>Reads x64 CM_RESOURCE_LIST snapshots. Message allocation does not prove the PCI MSI-X enable bit.</summary>
public static class LiveIrqResourceParser
{
    private static LiveIrqAllocation Unavailable(string reason) => new(false, false, false, [], 0, reason);

    public static LiveIrqAllocation ParseCmResourceList(ReadOnlySpan<byte> blob, bool translated = false)
    {
        const int descriptorSize = 20; // x64, four-byte packing
        if (blob.Length < 20) return Unavailable("CM_RESOURCE_LIST truncated");
        uint fullCount = BitConverter.ToUInt32(blob);
        if (fullCount is 0 or > 64) return Unavailable("Invalid CM_RESOURCE_LIST count");

        var vectors = new List<int>();
        int offset = 4;
        int descriptors = 0;
        bool messages = false, lines = false;

        for (int list = 0; list < fullCount; list++)
        {
            if (blob.Length - offset < 16) return Unavailable("Truncated resource header");
            uint count = BitConverter.ToUInt32(blob[(offset + 12)..]);
            offset += 16;
            if (count > (blob.Length - offset) / descriptorSize) return Unavailable("Truncated descriptors");

            for (int index = 0; index < count; index++)
            {
                var desc = blob.Slice(offset, descriptorSize);
                offset += descriptorSize;
                if (desc[0] == 5) // CmResourceTypeDeviceSpecific has trailing variable-length data.
                {
                    uint extra = BitConverter.ToUInt32(desc[4..]);
                    if (index + 1 != count || extra > blob.Length - offset)
                        return Unavailable("Invalid device-specific data");
                    offset += (int)extra;
                    continue;
                }

                if (desc[0] != 2) continue;
                descriptors++;
                bool message = (BitConverter.ToUInt16(desc[2..]) & 2) != 0;
                messages |= message;
                lines |= !message;
                // +6 is Raw.MessageCount or Translated.Group. The latter is never a count.
                int slots = message && !translated ? BitConverter.ToUInt16(desc[6..]) : 1;
                if (slots is < 1 or > 32 || (slots & (slots - 1)) != 0 || vectors.Count + slots > 2048)
                    return Unavailable("Invalid message count");

                // One entry per slot. Multi-message raw descriptors share a token, not N
                // individually observable CPU vector IDs. Do not invent sequential IDs.
                int vector = BitConverter.ToInt32(desc[8..]);
                for (int i = 0; i < slots; i++) vectors.Add(vector);
            }
        }

        if (offset != blob.Length || descriptors == 0) return Unavailable("Invalid or empty interrupt list");
        return new LiveIrqAllocation(true, messages, lines, vectors, descriptors,
            translated ? "PnP translated descriptors" : "PnP raw interrupt slots");
    }

    public static LiveIrqAllocation ParseResourcePair(byte[]? raw, byte[]? translated)
    {
        var a = raw is null ? null : ParseCmResourceList(raw);
        var b = translated is null ? null : ParseCmResourceList(translated, translated: true);
        if (a is not null && b is not null &&
            (a.DescriptorCount != b.DescriptorCount || a.HasMsiVectors != b.HasMsiVectors))
            return Unavailable("PnP resource snapshots disagree");

        var allocation = a ?? b;
        if (allocation is null || !allocation.IsStarted || (allocation.HasLegacyIntx && allocation.HasMsiVectors))
            return Unavailable("No consistent resource assignment");
        if (allocation.HasMsiVectors && allocation.DescriptorCount > 1 &&
            allocation.DescriptorCount != allocation.Vectors.Count)
            return Unavailable("Inconsistent multiple message descriptors");
        if (a is null && b is { HasMsiVectors: true, DescriptorCount: 1 })
            return Unavailable("Message count requires the raw descriptor");
        return b is not null && allocation.Vectors.Count == b.Vectors.Count ? b : allocation;
    }

    public static LiveIrqAllocation ReadForDevice(string deviceInstanceId)
    {
        try
        {
            var (raw, translated) = NativeCfgMgrAndUsbApi.ReadInterruptResources(deviceInstanceId);
            return ParseResourcePair(raw, translated);
        }
        catch (Exception ex) when (ex is UnauthorizedAccessException or System.Security.SecurityException or IOException)
        {
            return Unavailable("PnP resource map inaccessible");
        }
    }
}
