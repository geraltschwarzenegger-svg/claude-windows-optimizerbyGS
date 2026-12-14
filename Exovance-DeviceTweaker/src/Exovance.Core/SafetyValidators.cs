using System.Text.RegularExpressions;

namespace Exovance.Core;

public sealed record ValidationResult(bool IsValid, string? ErrorMessage = null, string? WarningMessage = null)
{
    public static ValidationResult Ok(string? warning = null) => new(true, null, warning);
    public static ValidationResult Fail(string error) => new(false, error, null);
}

public static partial class SafetyValidators
{
    private static readonly int[] ValidMsiLimits = [1, 2, 4, 8, 16, 32];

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

        if (!PciInstanceRegex().IsMatch(trimmed))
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
        if (!enableMsi)
        {
            if (!supportsIntx)
            {
                return ValidationResult.Fail("Cannot disable MSI on an MSI-only device (no INTx fallback line).");
            }

            return ValidationResult.Ok("Disabling MSI forces legacy INTx line-based interrupts.");
        }

        if (capability == MsiCapability.None)
        {
            return ValidationResult.Fail("Device does not advertise MSI or MSI-X capability.");
        }

        if (requestedLimit is null)
        {
            return ValidationResult.Ok();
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
                return ValidationResult.Fail($"Classic MSI limit must be a power of two in {{1, 2, 4, 8, 16, 32}} (got {limit}).");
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

        return ValidationResult.Ok();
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
        bool isHybridCpu)
    {
        if (logicalCpuCount <= 0)
        {
            return ValidationResult.Fail("Logical CPU count must be positive.");
        }

        if (baseProcessor < 0 || baseProcessor >= logicalCpuCount)
        {
            return ValidationResult.Fail($"*RssBaseProcNumber ({baseProcessor}) is out of range [0..{logicalCpuCount - 1}].");
        }

        if (maxProcessor < baseProcessor || maxProcessor >= logicalCpuCount)
        {
            return ValidationResult.Fail($"*RssMaxProcNumber ({maxProcessor}) must be within [{baseProcessor}..{logicalCpuCount - 1}].");
        }

        if (numQueues is <= 0)
        {
            return ValidationResult.Fail($"*NumRssQueues must be positive (got {numQueues}).");
        }

        if (maxProcessors is <= 0)
        {
            return ValidationResult.Fail($"*MaxRssProcessors must be positive (got {maxProcessors}).");
        }

        if (isHybridCpu && rssProfile != 4)
        {
            return ValidationResult.Ok(
                "Windows 11 Hybrid CPU detected without *RSSProfile=4 (ClosestProcessorStatic); NDIS may ignore base/max bounds and fall back to Balanced.");
        }

        return ValidationResult.Ok();
    }
}
