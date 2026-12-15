namespace Exovance.Core;

public enum DriverSignatureStatus
{
    Unknown,
    ValidEmbedded,
    ValidCatalog,
    NotSigned,
    InvalidOrUntrusted,
    FileMissing,
    Unavailable,
    PnpReportedSigned
}

/// <summary>
/// Factual, zero-guesswork driver metadata distinguishing PnP INF package metadata
/// from the actual kernel SYS binary and explicit signature verification sources.
/// </summary>
public sealed record DeviceDriverDetails(
    string? ServiceName,
    string? SysFileName,
    string? SysFileVersion,
    string? PackageVersion,
    string? InfName,
    string? InfSection,
    string? Provider,
    DateTimeOffset? DriverDate,
    DriverSignatureStatus SignatureStatus,
    string? SignerName,
    string? SignatureSource,
    string? DiagnosticNote = null)
{
    public bool HasPackageSysVersionMismatch =>
        !string.IsNullOrWhiteSpace(PackageVersion) &&
        !string.IsNullOrWhiteSpace(SysFileVersion) &&
        !NormalizeVersion(PackageVersion).Equals(NormalizeVersion(SysFileVersion), StringComparison.OrdinalIgnoreCase);

    public static string NormalizeVersion(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw)) return string.Empty;
        string trimmed = raw.Trim();
        int space = trimmed.IndexOf(' ', StringComparison.Ordinal);
        if (space > 0) trimmed = trimmed[..space];
        trimmed = trimmed.Replace(',', '.').Trim();
        if (Version.TryParse(trimmed, out var parsed))
        {
            return parsed.ToString();
        }
        return trimmed;
    }
}
