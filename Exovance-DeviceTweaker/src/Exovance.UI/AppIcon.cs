namespace Exovance.UI;

internal static class AppIcon
{
    // One shared multi-resolution icon for the lifetime of the process.
    internal static Icon Instance { get; } = new(typeof(AppIcon), "Exovance.ico");
}
