using System.Globalization;
using System.Text.RegularExpressions;
using Exovance.Core;

namespace Exovance.Diagnostics.Xhci;

public static partial class XhciInstanceIdParser
{
    [GeneratedRegex(@"VEN_([0-9A-F]{4})", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex VenRegex();

    [GeneratedRegex(@"DEV_([0-9A-F]{4})", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex DevRegex();

    [GeneratedRegex(@"SUBSYS_([0-9A-F]{8})", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex SubsysRegex();

    [GeneratedRegex(@"VID_([0-9A-F]{4})", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex VidRegex();

    [GeneratedRegex(@"PID_([0-9A-F]{4})", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex PidRegex();

    [GeneratedRegex(@";\s*\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*\)\s*$", RegexOptions.CultureInvariant)]
    private static partial Regex IndirectPciLocationTupleRegex();

    [GeneratedRegex(@"(\d+)\D+(\d+)\D+(\d+)\s*$", RegexOptions.CultureInvariant)]
    private static partial Regex TrailingThreeIntsRegex();

    /// <summary>
    /// Parses both indirect localized Windows 10/11 LocationInformation strings
    /// (e.g. "@system32\drivers\pci.sys,#65536;PCI bus %1, device %2, function %3;(0,13,0)")
    /// and plain strings ("PCI bus 0, device 20, function 0").
    /// </summary>
    public static PciLocationInfo ParsePciLocationInformation(string? locationInfo)
    {
        if (string.IsNullOrWhiteSpace(locationInfo))
        {
            return new PciLocationInfo(0, -1, -1, -1);
        }

        var trimmed = locationInfo.Trim();
        var mTuple = IndirectPciLocationTupleRegex().Match(trimmed);
        if (mTuple.Success)
        {
            return new PciLocationInfo(
                0,
                int.Parse(mTuple.Groups[1].Value, CultureInfo.InvariantCulture),
                int.Parse(mTuple.Groups[2].Value, CultureInfo.InvariantCulture),
                int.Parse(mTuple.Groups[3].Value, CultureInfo.InvariantCulture));
        }

        // Plain localized/English string without indirect ";(b,d,f)" suffix — take trailing 3 ints after last ';'
        int lastSemi = trimmed.LastIndexOf(';');
        var tail = lastSemi >= 0 ? trimmed[(lastSemi + 1)..] : trimmed;
        var mPlain = TrailingThreeIntsRegex().Match(tail);
        if (mPlain.Success)
        {
            return new PciLocationInfo(
                0,
                int.Parse(mPlain.Groups[1].Value, CultureInfo.InvariantCulture),
                int.Parse(mPlain.Groups[2].Value, CultureInfo.InvariantCulture),
                int.Parse(mPlain.Groups[3].Value, CultureInfo.InvariantCulture));
        }

        return new PciLocationInfo(0, -1, -1, -1);
    }

    /// <summary>
    /// Converts a Windows Raw Input / Device Interface path such as
    /// "\\?\HID#VID_1532&amp;PID_00B7&amp;MI_00#7&amp;1a2b3c4d&amp;0&amp;0000#{4d1e55b2-f16f-11cf-88cb-001111000030}"
    /// into a full PnP Device Instance ID "HID\VID_1532&amp;PID_00B7&amp;MI_00\7&amp;1a2b3c4d&amp;0&amp;0000"
    /// without truncating at the first '#'.
    /// </summary>
    public static string? TryDeviceInterfacePathToPnpInstanceId(string? devicePath)
    {
        if (string.IsNullOrWhiteSpace(devicePath))
        {
            return null;
        }

        var cleaned = devicePath.Trim();
        if (cleaned.StartsWith(@"\\?\", StringComparison.Ordinal) ||
            cleaned.StartsWith(@"\\.\", StringComparison.Ordinal))
        {
            cleaned = cleaned[4..];
        }
        else if (cleaned.StartsWith(@"\??\", StringComparison.Ordinal))
        {
            cleaned = cleaned[4..];
        }

        var parts = cleaned.Split('#', StringSplitOptions.RemoveEmptyEntries);
        if (parts.Length < 3)
        {
            return null;
        }

        // Standard PnP Device Interface format: <Enumerator>#<DeviceId>#<InstanceId>#{<InterfaceGuid>}
        // Strip trailing {GUID} (and any optional reference string after GUID) while preserving the full 3-part PnP ID.
        var pnpParts = new List<string>(3);
        foreach (var part in parts)
        {
            if (part.StartsWith('{') && part.EndsWith('}'))
            {
                break;
            }

            pnpParts.Add(part);
            if (pnpParts.Count == 3)
            {
                break;
            }
        }

        if (pnpParts.Count < 3)
        {
            return null;
        }

        return string.Join('\\', pnpParts).ToUpperInvariant();
    }

    public static (ushort VendorId, ushort DeviceId, uint SubsystemId) ParsePciIds(string? pnpInstanceId)
    {
        if (string.IsNullOrWhiteSpace(pnpInstanceId))
        {
            return (0, 0, 0);
        }

        ushort ven = TryParseHexU16(VenRegex().Match(pnpInstanceId));
        ushort dev = TryParseHexU16(DevRegex().Match(pnpInstanceId));
        uint subsys = TryParseHexU32(SubsysRegex().Match(pnpInstanceId));
        return (ven, dev, subsys);
    }

    public static (ushort VendorId, ushort ProductId) ParseUsbIds(string? pnpInstanceId)
    {
        if (string.IsNullOrWhiteSpace(pnpInstanceId))
        {
            return (0, 0);
        }

        ushort vid = TryParseHexU16(VidRegex().Match(pnpInstanceId));
        ushort pid = TryParseHexU16(PidRegex().Match(pnpInstanceId));
        return (vid, pid);
    }

    [GeneratedRegex(@"\bmic\b", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex MicrophoneWord();

    public static UsbDeviceRole ClassifyUsbDeviceRole(string? deviceName, string? serviceOrClass = null)
    {
        var text = $"{deviceName} {serviceOrClass}";
        if (string.IsNullOrWhiteSpace(text))
        {
            return UsbDeviceRole.Other;
        }

        if (ContainsAny(text, "hub", "root_hub"))
        {
            return UsbDeviceRole.Hub;
        }

        if (ContainsAny(text, "hyperpolling", "4k dongle", "8k dongle", "wireless dongle", "receiver", "lightspeed"))
        {
            return UsbDeviceRole.GamingDongle;
        }

        if (ContainsAny(text, "mouse", "viper", "deathadder", "superlight", "mchose l7", "finalmouse", "pulsar", "lamzu", "zowie", "wlmouse", "g pro"))
        {
            return UsbDeviceRole.Mouse;
        }

        if (ContainsAny(text, "keyboard", "irok", "wooting", "huntsman", "apex pro", "rapid trigger", "drunkdeer", "keychron"))
        {
            return UsbDeviceRole.Keyboard;
        }

        if (MicrophoneWord().IsMatch(text) || ContainsAny(text, "microphone", "микрофон", "fifine", "hyperx quadcast", "shure", "blue yeti", "rode", "maono", "elgato wave"))
        {
            return UsbDeviceRole.Microphone;
        }

        if (ContainsAny(text, "audio", "headset", "headphone", "dac", "sound", "realtek usb audio", "focusrite", "scarlett", "sound blaster"))
        {
            return UsbDeviceRole.Audio;
        }

        if (ContainsAny(text, "webcam", "camera", "brio", "c920", "c922", "capture", "cam link"))
        {
            return UsbDeviceRole.Camera;
        }

        if (ContainsAny(text, "bluetooth", "bt "))
        {
            return UsbDeviceRole.Bluetooth;
        }

        if (ContainsAny(text, "mass storage", "flash", "ssd", "uasp", "card reader", "external drive"))
        {
            return UsbDeviceRole.Storage;
        }

        if (ContainsAny(text, "xbox", "dualsense", "dualshock", "gamepad", "controller"))
        {
            return UsbDeviceRole.GameController;
        }

        return UsbDeviceRole.Other;
    }

    private static bool ContainsAny(string haystack, params string[] needles)
    {
        foreach (var n in needles)
        {
            if (haystack.Contains(n, StringComparison.OrdinalIgnoreCase))
            {
                return true;
            }
        }
        return false;
    }

    private static ushort TryParseHexU16(Match m)
    {
        if (m.Success && ushort.TryParse(m.Groups[1].Value, NumberStyles.HexNumber, CultureInfo.InvariantCulture, out ushort v))
        {
            return v;
        }
        return 0;
    }

    private static uint TryParseHexU32(Match m)
    {
        if (m.Success && uint.TryParse(m.Groups[1].Value, NumberStyles.HexNumber, CultureInfo.InvariantCulture, out uint v))
        {
            return v;
        }
        return 0;
    }
}
