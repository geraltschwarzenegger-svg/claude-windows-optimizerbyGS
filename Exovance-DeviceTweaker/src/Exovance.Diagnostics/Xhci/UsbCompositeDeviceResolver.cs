using System.Text.RegularExpressions;
using Exovance.Core;
using Exovance.Windows;

namespace Exovance.Diagnostics.Xhci;

public sealed record ResolvedUsbEndpointIdentity(
    string DisplayName,
    UsbDeviceRole Role);

/// <summary>
/// Resolves real hardware product names (e.g. "MCHOSE L7 Ultra", "Razer Viper V4 Pro", "IROK MG75V2",
/// "USB Gaming Microphone", "Integrated Camera") and exact peripheral roles for composite USB devices
/// instead of Windows generic "Составное USB устройство" / "USB Composite Device".
/// </summary>
public static partial class UsbCompositeDeviceResolver
{
    private static readonly string[] GenericJunkNames =
    [
        "составное usb устройство",
        "usb composite device",
        "устройство ввода usb",
        "usb input device",
        "hid-совместимая мышь",
        "hid-compliant mouse",
        "клавиатура hid",
        "hid keyboard device",
        "hid-совместимое устройство",
        "hid-compliant vendor-defined device",
        "hid-compliant system controller",
        "hid-compliant consumer control device",
        "hid-совместимое устройство управления",
        "универсальный usb-концентратор",
        "generic usb hub",
        "generic superspeed usb hub",
        "аудиоустройство usb",
        "usb audio device",
        "видеоустройство usb",
        "usb video device"
    ];

    // Strips Windows AudioEndpoint wrapper like "Микрофон (2- Fifine Microphone)" -> "Fifine Microphone"
    [GeneratedRegex(@"^(?:Микрофон|Microphone|Динамики|Speakers|Наушники|Headphones|Головной телефон|Headset)\s*\((?:\d+\s*-\s*)?(.+)\)$", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex AudioEndpointWrapperRegex();

    public static bool IsGenericOsPlaceholder(string? name)
    {
        if (string.IsNullOrWhiteSpace(name)) return true;
        var norm = name.Trim().ToLowerInvariant();
        foreach (var junk in GenericJunkNames)
        {
            if (norm == junk) return true;
        }
        return false;
    }

    public static ResolvedUsbEndpointIdentity Resolve(
        string? wmiFallbackName,
        string? rootBusReportedDesc,
        string? ioctlProductString,
        string? rootService,
        double? descriptorPollingHz,
        IReadOnlyList<NativeCfgMgrAndUsbApi.DevNodeDescendantInfo> descendants)
    {
        ArgumentNullException.ThrowIfNull(descendants);

        // A hub owns its downstream devices but must never inherit their identity or role.
        if (string.Equals(rootService, "USBHUB3", StringComparison.OrdinalIgnoreCase) ||
            string.Equals(rootService, "USBHUB", StringComparison.OrdinalIgnoreCase))
        {
            return new ResolvedUsbEndpointIdentity(PickNonGeneric(rootBusReportedDesc) ??
                PickNonGeneric(ioctlProductString) ?? PickNonGeneric(wmiFallbackName) ?? "USB Hub", UsbDeviceRole.Hub);
        }

        // Short-circuit host Bluetooth radios (e.g. Intel Wireless Bluetooth 8087:0033) so paired BTHENUM children
        // like "Intel Tile Device" or Bluetooth audio endpoints never overwrite the USB Bluetooth controller itself!
        if ((!string.IsNullOrWhiteSpace(rootService) &&
             (rootService.Contains("BTH", StringComparison.OrdinalIgnoreCase) ||
              rootService.Contains("IBTUSB", StringComparison.OrdinalIgnoreCase))) ||
            (!string.IsNullOrWhiteSpace(wmiFallbackName) &&
             wmiFallbackName.Contains("Bluetooth", StringComparison.OrdinalIgnoreCase)))
        {
            string btName = PickNonGeneric(wmiFallbackName)
                            ?? PickNonGeneric(rootBusReportedDesc)
                            ?? "Bluetooth Wireless Adapter";
            return new ResolvedUsbEndpointIdentity(btName, UsbDeviceRole.Bluetooth);
        }

        // 1. Pick the best human-readable hardware name (BusReported iProduct > IOCTL iProduct > non-generic child FriendlyName/BusReported > cleaned AudioEndpoint > WMI fallback)
        string? bestName = PickNonGeneric(rootBusReportedDesc)
                           ?? PickNonGeneric(ioctlProductString);

        if (bestName is null)
        {
            foreach (var d in descendants)
            {
                var candidate = UnwrapAudioPrefix(d.FriendlyName)
                                ?? PickNonGeneric(d.BusReportedDesc)
                                ?? PickNonGeneric(d.DeviceDesc);
                if (candidate is not null)
                {
                    bestName = candidate;
                    break;
                }
            }
        }

        bestName ??= PickNonGeneric(wmiFallbackName);

        // 2. Disambiguate Role using descendant PnP classes/services + proven composite precedence rules!
        bool hasAudioEndpointMic = false;
        bool hasAudioEndpointOut = false;
        bool hasUsbAudio = false;
        bool hasCamera = false;
        bool hasBluetooth = false;
        bool hasStorage = false;


        int? earliestMouseMi = null;
        int? earliestKeyboardMi = null;

        foreach (var d in descendants)
        {
            var cls = d.PnpClass ?? string.Empty;
            var svc = d.Service ?? string.Empty;
            var fn = $"{d.FriendlyName} {d.DeviceDesc} {d.BusReportedDesc}";

            if (cls.Equals("Camera", StringComparison.OrdinalIgnoreCase) ||
                cls.Equals("Image", StringComparison.OrdinalIgnoreCase) ||
                svc.Equals("usbvideo", StringComparison.OrdinalIgnoreCase))
            {
                hasCamera = true;
            }
            else if (cls.Equals("Bluetooth", StringComparison.OrdinalIgnoreCase) ||
                     svc.Contains("BTHUSB", StringComparison.OrdinalIgnoreCase))
            {
                hasBluetooth = true;
            }
            else if (svc.Equals("USBSTOR", StringComparison.OrdinalIgnoreCase) ||
                     svc.Equals("UASPStor", StringComparison.OrdinalIgnoreCase) ||
                     cls.Equals("DiskDrive", StringComparison.OrdinalIgnoreCase))
            {
                hasStorage = true;
            }
            else if (cls.Equals("AudioEndpoint", StringComparison.OrdinalIgnoreCase))
            {
                if (d.InstanceId.Contains("{0.0.1.", StringComparison.OrdinalIgnoreCase) ||
                    fn.Contains("Микрофон", StringComparison.OrdinalIgnoreCase) ||
                    fn.Contains("Microphone", StringComparison.OrdinalIgnoreCase))
                {
                    hasAudioEndpointMic = true;
                }
                else if (d.InstanceId.Contains("{0.0.0.", StringComparison.OrdinalIgnoreCase) ||
                         fn.Contains("Динамики", StringComparison.OrdinalIgnoreCase) ||
                         fn.Contains("Наушники", StringComparison.OrdinalIgnoreCase) ||
                         fn.Contains("Headphones", StringComparison.OrdinalIgnoreCase) ||
                         fn.Contains("Speakers", StringComparison.OrdinalIgnoreCase))
                {
                    hasAudioEndpointOut = true;
                }
                else
                {
                    hasUsbAudio = true;
                }
            }
            else if (cls.Equals("MEDIA", StringComparison.OrdinalIgnoreCase) ||
                     svc.StartsWith("usbaudio", StringComparison.OrdinalIgnoreCase))
            {
                hasUsbAudio = true;
            }
            else if (cls.Equals("Mouse", StringComparison.OrdinalIgnoreCase) ||
                     svc.Equals("mouhid", StringComparison.OrdinalIgnoreCase))
            {
                int mi = ExtractMiNumber(d.InstanceId);
                if (!earliestMouseMi.HasValue || mi < earliestMouseMi.Value) earliestMouseMi = mi;
            }
            else if (cls.Equals("Keyboard", StringComparison.OrdinalIgnoreCase) ||
                     svc.Equals("kbdhid", StringComparison.OrdinalIgnoreCase))
            {
                int mi = ExtractMiNumber(d.InstanceId);
                if (!earliestKeyboardMi.HasValue || mi < earliestKeyboardMi.Value) earliestKeyboardMi = mi;
            }
        }

        string combinedName = bestName ?? wmiFallbackName ?? "USB Device";
        UsbDeviceRole role;

        // Precedence Rule A: Audio / Microphone beats secondary &MI_03 HID volume/mute controls!
        if (hasAudioEndpointMic && hasAudioEndpointOut)
        {
            role = UsbDeviceRole.AudioDuplex;
        }
        else if (hasAudioEndpointMic || (hasUsbAudio && XhciInstanceIdParser.ClassifyUsbDeviceRole(combinedName) == UsbDeviceRole.Microphone))
        {
            role = UsbDeviceRole.Microphone;
        }
        else if (hasAudioEndpointOut || hasUsbAudio)
        {
            role = UsbDeviceRole.Audio;
        }
        else if (hasCamera)
        {
            role = UsbDeviceRole.Camera;
        }
        else if (hasBluetooth)
        {
            role = UsbDeviceRole.Bluetooth;
        }
        else if (hasStorage)
        {
            role = UsbDeviceRole.Storage;
        }
        else if (earliestMouseMi.HasValue && earliestKeyboardMi.HasValue)
        {
            // Precedence Rule B: Gaming Mice & Wireless 4K/8K Dongles expose BOTH mouhid and kbdhid (for macro buttons);
            // Gaming Keyboards can also expose secondary mouse macro interfaces.
            var nameHint = XhciInstanceIdParser.ClassifyUsbDeviceRole(combinedName);
            if (nameHint is UsbDeviceRole.GamingDongle or UsbDeviceRole.Mouse or UsbDeviceRole.Keyboard)
            {
                role = nameHint;
            }
            else if (descriptorPollingHz is >= 2000.0)
            {
                role = UsbDeviceRole.Mouse;
            }
            else
            {
                role = earliestMouseMi.Value <= earliestKeyboardMi.Value
                    ? UsbDeviceRole.Mouse
                    : UsbDeviceRole.Keyboard;
            }
        }
        else if (earliestMouseMi.HasValue)
        {
            var hint = XhciInstanceIdParser.ClassifyUsbDeviceRole(combinedName);
            role = hint == UsbDeviceRole.GamingDongle ? UsbDeviceRole.GamingDongle : UsbDeviceRole.Mouse;
        }
        else if (earliestKeyboardMi.HasValue)
        {
            role = UsbDeviceRole.Keyboard;
        }
        else
        {
            role = XhciInstanceIdParser.ClassifyUsbDeviceRole(combinedName, rootService);
        }

        // If device still had only a generic OS name, synthesize a clean role-specific title instead of "Составное USB устройство"!
        string finalName = bestName ?? SynthesizeFriendlyFallback(role, wmiFallbackName);
        return new ResolvedUsbEndpointIdentity(finalName, role);
    }

    private static string? PickNonGeneric(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw)) return null;
        var trimmed = raw.Trim();
        return IsGenericOsPlaceholder(trimmed) ? null : trimmed;
    }

    private static string? UnwrapAudioPrefix(string? friendlyName)
    {
        var nonGen = PickNonGeneric(friendlyName);
        if (nonGen is null) return null;
        var m = AudioEndpointWrapperRegex().Match(nonGen);
        if (m.Success)
        {
            var inner = m.Groups[1].Value.Trim();
            return IsGenericOsPlaceholder(inner) ? nonGen : inner;
        }
        return nonGen;
    }

    private static int ExtractMiNumber(string instanceId)
    {
        int idx = instanceId.IndexOf("&MI_", StringComparison.OrdinalIgnoreCase);
        if (idx >= 0 && idx + 6 <= instanceId.Length &&
            int.TryParse(instanceId.AsSpan(idx + 4, 2), System.Globalization.NumberStyles.HexNumber, System.Globalization.CultureInfo.InvariantCulture, out int mi))
        {
            return mi;
        }
        return 0;
    }

    private static string SynthesizeFriendlyFallback(UsbDeviceRole role, string? rawWmi) => role switch
    {
        UsbDeviceRole.Mouse => "USB Gaming / HID Mouse",
        UsbDeviceRole.GamingDongle => "USB Wireless Mouse Receiver",
        UsbDeviceRole.Keyboard => "USB HID Keyboard",
        UsbDeviceRole.Microphone => "USB Microphone",
        UsbDeviceRole.Audio => "USB Audio",
        UsbDeviceRole.AudioDuplex => "USB Audio Input / Output",
        UsbDeviceRole.Camera => "Integrated / USB Camera",
        UsbDeviceRole.Bluetooth => "Bluetooth Wireless Adapter",
        UsbDeviceRole.Storage => "USB Mass Storage Drive",
        UsbDeviceRole.Hub => "USB Hub",
        _ => string.IsNullOrWhiteSpace(rawWmi) ? "USB Peripheral" : rawWmi.Trim()
    };
}
