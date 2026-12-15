using System.Text.RegularExpressions;

namespace Exovance.Core;

public sealed record ValidationResult(bool IsValid, string? ErrorMessage = null, string? WarningMessage = null)
{
    public static ValidationResult Ok(string? warning = null) => new(true, null, warning);
    public static ValidationResult Fail(string error) => new(false, error, null);
}

public static partial class SafetyValidators
{
    private static readonly int[] ValidMsiLimits = [1, 2, 4, 8, 16];

    [GeneratedRegex(@"^PCI\\VEN_[0-9A-F]{4}&DEV_[0-9A-F]{4}(&SUBSYS_[0-9A-F]{8})?(&REV_[0-9A-F]{2})?\\[0-9A-Z&_]+$", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant)]
    private static partial Regex PciInstanceRegex();

    public static ValidationResult ValidatePciInstanceId(string? instanceId)
    {
        if (string.IsNullOrWhiteSpace(instanceId))
        {
            return ValidationResult.Fail("PCI device instance ID is empty.");
        }

        var trimmed = instanceId.Trim();
        if (trimmed.Contains("..", StringComparison.Ordinal) || trimmed.Contains('/', StringComparison.Ordinal))
        {
            return ValidationResult.Fail($"PCI device instance ID contains illegal path characters: '{trimmed}'.");
        }

        if (trimmed.Length != instanceId.Length || !PciInstanceRegex().IsMatch(trimmed))
        {
            return ValidationResult.Fail($"Instance ID '{trimmed}' is not a valid PCI hardware device instance.");
        }

        return ValidationResult.Ok();
    }

    public static ValidationResult ValidateMsiRequest(
        bool enableMsi,
        int? requestedLimit,
        MsiCapability capability,
        int? maxSupportedMessages,
        bool supportsIntx)
    {
        if (!enableMsi && !supportsIntx)
        {
            return ValidationResult.Fail("Cannot disable MSI on an MSI-only device (no INTx fallback line).");
        }

        if (capability is not (MsiCapability.Msi or MsiCapability.MsiX))
        {
            return ValidationResult.Fail("Device does not advertise MSI or MSI-X capability.");
        }

        var valid = enableMsi ? ValidationResult.Ok() : ValidationResult.Ok("Disabling MSI forces legacy INTx line-based interrupts.");
        if (requestedLimit is null)
        {
            return valid;
        }

        var limit = requestedLimit.Value;
        if (limit <= 0)
        {
            return ValidationResult.Fail($"MSI message limit must be positive (got {limit}).");
        }

        if (capability == MsiCapability.Msi)
        {
            if (!ValidMsiLimits.Contains(limit))
            {
                return ValidationResult.Fail($"Classic MSI limit must be a power of two in {{1, 2, 4, 8, 16}} (got {limit}).");
            }
        }
        else if (capability == MsiCapability.MsiX && limit > 2048)
        {
            return ValidationResult.Fail($"MSI-X limit cannot exceed 2048 (got {limit}).");
        }

        if (maxSupportedMessages is > 0 && limit > maxSupportedMessages.Value)
        {
            return ValidationResult.Fail($"Requested MSI limit {limit} exceeds hardware capability ({maxSupportedMessages.Value}).");
        }

        return valid;
    }

    public static ValidationResult ValidateAffinityMask(
        ulong mask,
        int groupNumber,
        int groupLogicalCpuCount,
        bool allowCore0 = false)
    {
        if (groupNumber < 0)
        {
            return ValidationResult.Fail($"Invalid processor group number: {groupNumber}.");
        }

        if (groupLogicalCpuCount is <= 0 or > 64)
        {
            return ValidationResult.Fail($"Invalid logical CPU count in group {groupNumber}: {groupLogicalCpuCount}.");
        }

        if (mask == 0)
        {
            return ValidationResult.Fail("Affinity mask cannot be zero when Policy=SpecifiedProcessors.");
        }

        ulong validMask = groupLogicalCpuCount == 64 ? ulong.MaxValue : ((1UL << groupLogicalCpuCount) - 1UL);
        if ((mask & ~validMask) != 0)
        {
            return ValidationResult.Fail($"Affinity mask 0x{mask:X} references logical CPUs outside group {groupNumber} (0..{groupLogicalCpuCount - 1}).");
        }

        if (!allowCore0 && groupNumber == 0 && (mask & 1UL) != 0)
        {
            return ValidationResult.Ok("Pinning IRQ to CPU 0 may contend with Windows system timers and DPCs.");
        }

        return ValidationResult.Ok();
    }

    public static ValidationResult ValidateRssConfiguration(
        int baseProcessor,
        int maxProcessor,
        int? numQueues,
        int? maxProcessors,
        int logicalCpuCount,
        int? rssProfile,
        bool isHybridCpu,
        RssCapabilities? capabilities = null)
    {
        if (logicalCpuCount is <= 0 or > 64)
        {
            return ValidationResult.Fail("Logical CPU count must fit processor group 0 (1..64).");
        }

        if (baseProcessor < 0 || baseProcessor >= logicalCpuCount)
        {
            return ValidationResult.Fail($"*RssBaseProcNumber ({baseProcessor}) is out of range [0..{logicalCpuCount - 1}].");
        }

        if (maxProcessor < baseProcessor || maxProcessor >= logicalCpuCount)
        {
            return ValidationResult.Fail($"*RssMaxProcNumber ({maxProcessor}) must be within [{baseProcessor}..{logicalCpuCount - 1}].");
        }

        if (numQueues is <= 0 or > 2048)
        {
            return ValidationResult.Fail($"*NumRssQueues must be between 1 and 2048 (got {numQueues}).");
        }

        if (numQueues.HasValue && capabilities is not null && !capabilities.IsQueueCountAllowed(numQueues.Value))
        {
            string allowed = capabilities.SupportedQueueValues is { Count: > 0 }
                ? $"[{string.Join(", ", capabilities.SupportedQueueValues)}]"
                : $"[{capabilities.MinQueues?.ToString(System.Globalization.CultureInfo.InvariantCulture) ?? "1"}..{capabilities.MaxQueues?.ToString(System.Globalization.CultureInfo.InvariantCulture) ?? "?"}]";
            return ValidationResult.Fail($"*NumRssQueues={numQueues.Value} is not supported by this adapter (allowed: {allowed}).");
        }

        if (maxProcessors is <= 0 || (maxProcessors.HasValue && maxProcessors.Value > logicalCpuCount))
        {
            return ValidationResult.Fail($"*MaxRssProcessors must be between 1 and {logicalCpuCount} (got {maxProcessors}).");
        }

        // Microsoft, "Standardized INF Keywords for RSS": Balanced (6)
        // does not support *RssBaseProcNumber or *RssMaxProcNumber.
        if (rssProfile is < 1 or > 5)
        {
            return ValidationResult.Fail("Custom RSS bounds require a profile from 1 to 5. Balanced (6) does not accept processor bounds.");
        }

        if (rssProfile.HasValue && capabilities is not null && !capabilities.IsProfileAllowed(rssProfile.Value))
        {
            return ValidationResult.Fail($"*RSSProfile={rssProfile.Value} is not listed in this adapter's supported profiles.");
        }

        if (isHybridCpu && rssProfile is null)
        {
            return ValidationResult.Ok(
                "On hybrid CPUs the default RSS profile may be Balanced. Select a compatible profile such as *RSSProfile=4 (NUMAScalingStatic) for custom bounds.");
        }

        return ValidationResult.Ok();
    }
}
