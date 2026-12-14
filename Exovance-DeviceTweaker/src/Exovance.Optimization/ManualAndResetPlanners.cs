using Exovance.Core;

namespace Exovance.Optimization;

public sealed record ManualDeviceEdit(
    PciDeviceSnapshot Device,
    bool EnableMsi,
    int? MsiLimit,
    IrqPolicy Policy,
    IrqPriority Priority,
    ulong? AffinityMask,
    ManualRssEdit? RssEdit = null);

public sealed record ManualPlanBuildResult(
    bool IsValid,
    IReadOnlyList<string> ValidationErrors,
    IReadOnlyList<string> ValidationWarnings,
    ExecutionPlan? Plan);

public static class ManualEditPlanBuilder
{
    public static ManualPlanBuildResult BuildPlan(
        string snapshotId,
        int group0LogicalCpuCount,
        IReadOnlyList<ManualDeviceEdit> edits,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId,
        bool isHybridCpu = false)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(snapshotId);
        ArgumentNullException.ThrowIfNull(edits);
        ArgumentNullException.ThrowIfNull(currentStatesByCanonicalId);

        var errors = new List<string>();
        var warnings = new List<string>();
        var intents = new List<PlanIntent>();

        foreach (var edit in edits)
        {
            var dev = edit.Device;
            if (dev.NetworkDetails?.IsVirtual == true || dev.GpuClass == GpuClass.Virtual)
            {
                errors.Add($"{dev.FriendlyName}: Virtual devices are strictly read-only and cannot be modified.");
                continue;
            }

            var idVal = SafetyValidators.ValidatePciInstanceId(dev.InstanceId);
            if (!idVal.IsValid)
            {
                errors.Add($"{dev.FriendlyName}: {idVal.ErrorMessage}");
                continue;
            }

            if (dev.MsiCapability != MsiCapability.None)
            {
                var msiVal = SafetyValidators.ValidateMsiRequest(
                    edit.EnableMsi,
                    edit.MsiLimit,
                    dev.MsiCapability,
                    dev.MsiMaxSupported,
                    dev.SupportsIntx);
                if (!msiVal.IsValid)
                {
                    errors.Add($"{dev.FriendlyName}: {msiVal.ErrorMessage}");
                    continue;
                }
                if (!string.IsNullOrWhiteSpace(msiVal.WarningMessage))
                {
                    warnings.Add($"{dev.FriendlyName}: {msiVal.WarningMessage}");
                }
            }

            if (edit.Policy == IrqPolicy.SpecifiedProcessors)
            {
                var affVal = SafetyValidators.ValidateAffinityMask(
                    edit.AffinityMask ?? 0UL,
                    dev.AffinityGroup,
                    group0LogicalCpuCount,
                    allowCore0: false);
                if (!affVal.IsValid)
                {
                    errors.Add($"{dev.FriendlyName}: {affVal.ErrorMessage}");
                    continue;
                }
                if (!string.IsNullOrWhiteSpace(affVal.WarningMessage))
                {
                    warnings.Add($"{dev.FriendlyName}: {affVal.WarningMessage}");
                }
            }

            var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{dev.InstanceId}";
            var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
            var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";
            string reason = $"Manual configuration for {dev.FriendlyName}.";

            if (dev.MsiCapability != MsiCapability.None)
            {
                intents.Add(new PlanIntent(
                    new SettingTarget(dev.InstanceId, msiKey, "MSISupported"),
                    StateValue.Dword(edit.EnableMsi ? 1u : 0u),
                    reason));

                intents.Add(new PlanIntent(
                    new SettingTarget(dev.InstanceId, msiKey, "MessageNumberLimit"),
                    edit.MsiLimit.HasValue ? StateValue.Dword((uint)edit.MsiLimit.Value) : StateValue.Absent(),
                    reason));
            }

            intents.Add(new PlanIntent(
                new SettingTarget(dev.InstanceId, affKey, "DevicePolicy"),
                edit.Policy == IrqPolicy.MachineDefault ? StateValue.Absent() : StateValue.Dword((uint)edit.Policy),
                reason));

            intents.Add(new PlanIntent(
                new SettingTarget(dev.InstanceId, affKey, "DevicePriority"),
                edit.Priority == IrqPriority.Undefined ? StateValue.Absent() : StateValue.Dword((uint)edit.Priority),
                reason));

            intents.Add(new PlanIntent(
                new SettingTarget(dev.InstanceId, affKey, "AssignmentSetOverride"),
                edit.Policy == IrqPolicy.SpecifiedProcessors && edit.AffinityMask is > 0
                    ? StateValue.FromAffinityMask(edit.AffinityMask.Value)
                    : StateValue.Absent(),
                reason));

            if (edit.RssEdit is not null && edit.RssEdit.Mode != RssEditMode.KeepCurrent)
            {
                var (rssIntents, rssErrors, rssWarnings) = RssPlanBuilder.BuildRssIntents(
                    dev, edit.RssEdit, group0LogicalCpuCount, isHybridCpu);
                errors.AddRange(rssErrors);
                warnings.AddRange(rssWarnings);
                intents.AddRange(rssIntents);
            }
        }

        if (errors.Count > 0)
        {
            return new ManualPlanBuildResult(false, errors, warnings, null);
        }

        var plan = PlanDiffEngine.Compute(snapshotId, "Manual Apply", currentStatesByCanonicalId, intents);
        return new ManualPlanBuildResult(true, errors, warnings, plan);
    }
}

public static class ResetToDefaultsPlanner
{
    public static ExecutionPlan BuildResetPlan(
        string snapshotId,
        IReadOnlyList<PciDeviceSnapshot> devices,
        IReadOnlyDictionary<string, StateValue> currentStatesByCanonicalId)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(snapshotId);
        ArgumentNullException.ThrowIfNull(devices);
        ArgumentNullException.ThrowIfNull(currentStatesByCanonicalId);

        var intents = new List<PlanIntent>();
        foreach (var dev in devices)
        {
            if (dev.NetworkDetails?.IsVirtual == true || dev.GpuClass == GpuClass.Virtual)
            {
                continue;
            }

            if (!SafetyValidators.ValidatePciInstanceId(dev.InstanceId).IsValid)
            {
                continue;
            }

            var enumBase = $@"SYSTEM\CurrentControlSet\Enum\{dev.InstanceId}";
            var msiKey = $@"{enumBase}\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties";
            var affKey = $@"{enumBase}\Device Parameters\Interrupt Management\Affinity Policy";
            string reason = $"Reset affinity & custom overrides to Windows defaults for {dev.FriendlyName} (preserving MSI enabled safety).";

            // Reset custom affinity/policy/priority/limit overrides to Absent while NEVER forcing MSI off!
            intents.Add(new PlanIntent(new SettingTarget(dev.InstanceId, msiKey, "MessageNumberLimit"), StateValue.Absent(), reason));
            intents.Add(new PlanIntent(new SettingTarget(dev.InstanceId, affKey, "DevicePolicy"), StateValue.Absent(), reason));
            intents.Add(new PlanIntent(new SettingTarget(dev.InstanceId, affKey, "DevicePriority"), StateValue.Absent(), reason));
            intents.Add(new PlanIntent(new SettingTarget(dev.InstanceId, affKey, "AssignmentSetOverride"), StateValue.Absent(), reason));
        }

        return PlanDiffEngine.Compute(snapshotId, "Reset to Windows Defaults", currentStatesByCanonicalId, intents);
    }
}
