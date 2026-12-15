using System.Globalization;
using Exovance.Core;

namespace Exovance.Optimization;

public enum RssEditMode
{
    KeepCurrent,
    EnabledCustom,
    Disabled
}

public sealed record ManualRssEdit(
    RssEditMode Mode,
    int? Profile,
    int? BaseProcessor,
    int? MaxProcessor,
    int? NumQueues,
    int? MaxProcessors);

public static class RssPlanBuilder
{
    public static (IReadOnlyList<PlanIntent> Intents, IReadOnlyList<string> Errors, IReadOnlyList<string> Warnings)
        BuildRssIntents(
            PciDeviceSnapshot device,
            ManualRssEdit edit,
            int group0LogicalCpuCount,
            bool isHybridCpu)
    {
        ArgumentNullException.ThrowIfNull(device);
        ArgumentNullException.ThrowIfNull(edit);

        var intents = new List<PlanIntent>();
        var errors = new List<string>();
        var warnings = new List<string>();

        if (edit.Mode == RssEditMode.KeepCurrent)
        {
            return (intents, errors, warnings);
        }

        if (device.NetworkDetails is null)
        {
            errors.Add($"{device.FriendlyName}: Device has no network adapter metadata for RSS.");
            return (intents, errors, warnings);
        }

        var nic = device.NetworkDetails;
        if (nic.IsVirtual || nic.DriverModel == NetworkDriverModel.Virtual)
        {
            errors.Add($"{device.FriendlyName}: Virtual network adapters do not support RSS modifications.");
            return (intents, errors, warnings);
        }

        if (device.Category != DeviceCategory.Network ||
            !SafetyValidators.ValidatePciInstanceId(device.InstanceId).IsValid ||
            !string.Equals(device.InstanceId, nic.InstanceId, StringComparison.OrdinalIgnoreCase))
        {
            errors.Add($"{device.FriendlyName}: RSS metadata must match the selected PCI network adapter.");
            return (intents, errors, warnings);
        }

        if (nic.RegistryRss.Enabled is null && nic.LiveCimRss is not { CimSource: 2, Enabled: not null })
        {
            errors.Add($"{device.FriendlyName}: Driver does not expose RSS state. Keep current settings.");
            return (intents, errors, warnings);
        }

        if (string.IsNullOrWhiteSpace(nic.ClassRegistryPath))
        {
            errors.Add($"{device.FriendlyName}: Network adapter Control\\Class registry path could not be resolved.");
            return (intents, errors, warnings);
        }

        string classKey = nic.ClassRegistryPath;
        if (edit.Mode == RssEditMode.Disabled)
        {
            string disableReason = $"Disable RSS (*RSS=0) on {device.FriendlyName}.";
            intents.Add(new PlanIntent(
                new SettingTarget(device.InstanceId, classKey, "*RSS", OperationKind.NetworkRssValue),
                StateValue.Text("0"),
                disableReason));
            return (intents, errors, warnings);
        }

        // Never silently pin to CPU 0 when an incomplete edit reaches this API.
        if (edit.Mode != RssEditMode.EnabledCustom || edit.BaseProcessor is not int baseProc ||
            edit.MaxProcessor is not int maxProc || edit.Profile is null)
        {
            errors.Add($"{device.FriendlyName}: Custom RSS needs an explicit profile and both processor bounds.");
            return (intents, errors, warnings);
        }
        var caps = nic.RssCapabilities;
        if (caps is not { SupportsProfile: true, SupportsBaseProc: true, SupportsMaxProc: true })
        {
            errors.Add($"{device.FriendlyName}: Driver support for the RSS profile and both CPU bounds could not be confirmed. Keep current settings.");
            return (intents, errors, warnings);
        }
        if (nic.RegistryRss is { BaseProcessorGroup: > 0 } or { MaxProcessorGroup: > 0 } ||
            nic.LiveCimRss is { BaseProcessorGroup: > 0 } or { MaxProcessorGroup: > 0 })
        {
            errors.Add($"{device.FriendlyName}: Custom RSS editing is limited to processor group 0.");
            return (intents, errors, warnings);
        }
        var validation = SafetyValidators.ValidateRssConfiguration(
            baseProc,
            maxProc,
            edit.NumQueues,
            edit.MaxProcessors,
            group0LogicalCpuCount,
            edit.Profile,
            isHybridCpu,
            caps);

        if (!validation.IsValid)
        {
            errors.Add($"{device.FriendlyName}: {validation.ErrorMessage}");
            return (intents, errors, warnings);
        }

        if (!string.IsNullOrWhiteSpace(validation.WarningMessage))
        {
            warnings.Add($"{device.FriendlyName}: {validation.WarningMessage}");
        }

        string reason = $"Configure RSS on {device.FriendlyName} (Base={baseProc}, Max={maxProc}, Queues={edit.NumQueues?.ToString(CultureInfo.InvariantCulture) ?? "Default"}, Profile={edit.Profile?.ToString(CultureInfo.InvariantCulture) ?? "Default"}).";

        // Windows NDIS / NetAdapterCx INF keywords under Control\Class\{4d36e972-...}\NNNN are REG_SZ strings!
        intents.Add(new PlanIntent(
            new SettingTarget(device.InstanceId, classKey, "*RSS", OperationKind.NetworkRssValue),
            StateValue.Text("1"),
            reason));

        if (edit.Profile.HasValue && caps.SupportsProfile)
        {
            intents.Add(new PlanIntent(
                new SettingTarget(device.InstanceId, classKey, "*RSSProfile", OperationKind.NetworkRssValue),
                StateValue.Text(edit.Profile.Value.ToString(CultureInfo.InvariantCulture)),
                reason));
        }

        if (caps.SupportsBaseProc)
        {
            intents.Add(new PlanIntent(
                new SettingTarget(device.InstanceId, classKey, "*RssBaseProcNumber", OperationKind.NetworkRssValue),
                StateValue.Text(baseProc.ToString(CultureInfo.InvariantCulture)),
                reason));
        }

        if (caps.SupportsMaxProc)
        {
            intents.Add(new PlanIntent(
                new SettingTarget(device.InstanceId, classKey, "*RssMaxProcNumber", OperationKind.NetworkRssValue),
                StateValue.Text(maxProc.ToString(CultureInfo.InvariantCulture)),
                reason));
        }

        if (edit.NumQueues.HasValue && caps.SupportsQueueCount)
        {
            intents.Add(new PlanIntent(
                new SettingTarget(device.InstanceId, classKey, "*NumRssQueues", OperationKind.NetworkRssValue),
                StateValue.Text(edit.NumQueues.Value.ToString(CultureInfo.InvariantCulture)),
                reason));
        }

        if (edit.MaxProcessors.HasValue && caps.SupportsMaxProcessors)
        {
            intents.Add(new PlanIntent(
                new SettingTarget(device.InstanceId, classKey, "*MaxRssProcessors", OperationKind.NetworkRssValue),
                StateValue.Text(edit.MaxProcessors.Value.ToString(CultureInfo.InvariantCulture)),
                reason));
        }

        return (intents, errors, warnings);
    }
}
