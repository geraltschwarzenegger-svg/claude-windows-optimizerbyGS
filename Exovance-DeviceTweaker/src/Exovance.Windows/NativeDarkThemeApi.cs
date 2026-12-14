using System.Runtime.InteropServices;

namespace Exovance.Windows;

/// <summary>
/// Pure user-mode Windows 10/11 Dark Mode chrome integration (dwmapi.dll &amp; uxtheme.dll).
/// Eliminates white titlebars and white classic Win32 scrollbars on scrollable panels and ListViews.
/// </summary>
public static partial class NativeDarkThemeApi
{
    private const int DwmwaUseImmersiveDarkMode = 20;
    private const int DwmwaBorderColor = 34;
    private const int DwmwaCaptionColor = 35;
    private const int DwmwaTextColor = 36;

    [LibraryImport("dwmapi.dll")]
    private static partial int DwmSetWindowAttribute(
        nint hwnd,
        int dwAttribute,
        ref int pvAttribute,
        int cbAttribute);

    [LibraryImport("uxtheme.dll", StringMarshalling = StringMarshalling.Utf16)]
    private static partial int SetWindowTheme(
        nint hwnd,
        string? pszSubAppName,
        string? pszSubIdList);

    public static void ApplyImmersiveDarkWindowChrome(nint hwnd, int captionColorRefBgr = 0x0022160F, int textColorRefBgr = 0x00F9F5F1, int borderColorRefBgr = 0x003B291E)
    {
        if (hwnd == nint.Zero)
        {
            return;
        }

        try
        {
            int dark = 1;
            _ = DwmSetWindowAttribute(hwnd, DwmwaUseImmersiveDarkMode, ref dark, sizeof(int));
            _ = DwmSetWindowAttribute(hwnd, DwmwaCaptionColor, ref captionColorRefBgr, sizeof(int));
            _ = DwmSetWindowAttribute(hwnd, DwmwaTextColor, ref textColorRefBgr, sizeof(int));
            _ = DwmSetWindowAttribute(hwnd, DwmwaBorderColor, ref borderColorRefBgr, sizeof(int));
        }
        catch
        {
            // Older Windows 10 builds ignore unsupported attributes gracefully
        }
    }

    public static void ApplyDarkScrollbars(nint hwnd)
    {
        if (hwnd == nint.Zero)
        {
            return;
        }

        try
        {
            _ = SetWindowTheme(hwnd, "DarkMode_Explorer", null);
        }
        catch
        {
            // Graceful no-op if theme engine unavailable
        }
    }
}
