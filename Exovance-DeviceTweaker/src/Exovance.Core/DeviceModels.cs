namespace Exovance.Core;

public enum DeviceCategory
{
    Gpu,
    UsbXhci,
    Network,
    Audio,
    Storage,
    Other
}

public enum GpuClass
{
    Discrete,
    Integrated,
    Virtual,
    Unknown
}

public enum IrqPriority
{
    Undefined = 0,
    Low = 1,
    Normal = 2,
    High = 3
}

public enum IrqPolicy
{
    MachineDefault = 0,
    AllCloseProcessors = 1,
    OneCloseProcessor = 2,
    AllProcessorsInMachine = 3,
    SpecifiedProcessors = 4,
    SpreadMessagesAcrossAllProcessors = 5
}

public enum MsiCapability
{
    None,
    Msi,
    MsiX
}

public enum PowerSavingSupportState
{
    Unknown,
    Unsupported,
    Disabled,
    Enabled
}

public enum StateValueKind
{
    Absent,
    Dword,
    Qword,
    Binary,
    Text,
    Unknown
}

public sealed record StateValue
{
    public StateValueKind Kind { get; init; }
    public uint? DwordValue { get; init; }
    public ulong? QwordValue { get; init; }
    public byte[]? BinaryValue { get; init; }
    public string? StringValue { get; init; }
    public string? UnknownReason { get; init; }

    public static StateValue Absent() => new() { Kind = StateValueKind.Absent };
    public static StateValue Dword(uint value) => new() { Kind = StateValueKind.Dword, DwordValue = value };
    public static StateValue Qword(ulong value) => new() { Kind = StateValueKind.Qword, QwordValue = value };
    public static StateValue Binary(byte[] bytes) => new() { Kind = StateValueKind.Binary, BinaryValue = NormalizeBinaryMask(bytes) };
    public static StateValue Text(string value) => new() { Kind = StateValueKind.Text, StringValue = value.Trim() };
    public static StateValue Unknown(string reason) => new() { Kind = StateValueKind.Unknown, UnknownReason = reason.Trim() };

    public static byte[] NormalizeBinaryMask(byte[] bytes)
    {
        ArgumentNullException.ThrowIfNull(bytes);
        // Strip trailing zero bytes above 8 bytes, or canonicalize 4-byte vs 8-byte little-endian masks
        // into an 8-byte LE representation when length <= 8 so 0x00000004 (4B) == 0x0000000000000004 (8B).
        if (bytes.Length == 0)
        {
            return Array.Empty<byte>();
        }

        if (bytes.Length <= 8)
        {
            var normalized = new byte[8];
            Array.Copy(bytes, normalized, bytes.Length);
            return normalized;
        }

        var copy = new byte[bytes.Length];
        Array.Copy(bytes, copy, bytes.Length);
        return copy;
    }

    public static StateValue FromAffinityMask(ulong mask)
    {
        return Binary(BitConverter.GetBytes(mask));
    }

    public ulong? TryAsAffinityMask()
    {
        if (Kind != StateValueKind.Binary || BinaryValue is null || BinaryValue.Length == 0)
        {
            return null;
        }

        if (BinaryValue.Length <= 8)
        {
            Span<byte> buf = stackalloc byte[8];
            BinaryValue.CopyTo(buf);
            return BitConverter.ToUInt64(buf);
        }

        return null;
    }

    public string FormatDisplay() => Kind switch
    {
        StateValueKind.Absent => "<Absent>",
        StateValueKind.Dword => $"DWORD({DwordValue!.Value})",
        StateValueKind.Qword => $"QWORD(0x{QwordValue!.Value:X})",
        StateValueKind.Binary when TryAsAffinityMask() is ulong mask => $"MASK(0x{mask:X})",
        StateValueKind.Binary => $"BINARY({Convert.ToHexString(BinaryValue ?? Array.Empty<byte>())})",
        StateValueKind.Text => $"\"{StringValue}\"",
        StateValueKind.Unknown => $"<Unknown: {UnknownReason}>",
        _ => "<Unknown>"
    };

    public bool Equals(StateValue? other)
    {
        if (other is null || Kind != other.Kind)
        {
            return false;
        }

        return Kind switch
        {
            StateValueKind.Absent => true,
            StateValueKind.Dword => DwordValue == other.DwordValue,
            StateValueKind.Qword => QwordValue == other.QwordValue,
            StateValueKind.Binary => BinaryEquals(BinaryValue, other.BinaryValue),
            StateValueKind.Text => string.Equals(StringValue, other.StringValue, StringComparison.OrdinalIgnoreCase),
            StateValueKind.Unknown => string.Equals(UnknownReason, other.UnknownReason, StringComparison.Ordinal),
            _ => false
        };
    }

    public override int GetHashCode()
    {
        return Kind switch
        {
            StateValueKind.Absent => HashCode.Combine(Kind),
            StateValueKind.Dword => HashCode.Combine(Kind, DwordValue),
            StateValueKind.Qword => HashCode.Combine(Kind, QwordValue),
            StateValueKind.Binary => BinaryHashCode(BinaryValue),
            StateValueKind.Text => HashCode.Combine(Kind, StringValue?.ToUpperInvariant()),
            StateValueKind.Unknown => HashCode.Combine(Kind, UnknownReason),
            _ => HashCode.Combine(Kind)
        };
    }

    private static bool BinaryEquals(byte[]? a, byte[]? b)
    {
        if (a is null && b is null) return true;
        if (a is null || b is null) return false;
        var na = NormalizeBinaryMask(a);
        var nb = NormalizeBinaryMask(b);
        return na.AsSpan().SequenceEqual(nb);
    }

    private static int BinaryHashCode(byte[]? bytes)
    {
        var hc = new HashCode();
        hc.Add(StateValueKind.Binary);
        if (bytes is not null)
        {
            foreach (var b in NormalizeBinaryMask(bytes))
            {
                hc.Add(b);
            }
        }
        return hc.ToHashCode();
    }
}
