using Exovance.Core;

namespace Exovance.Recovery;

public interface IStateStore
{
    StateValue Read(SettingTarget target);
    void Write(SettingTarget target, StateValue value);
}

public enum ApplyStatus
{
    NoChangesNeeded,
    Succeeded,
    BlockedByUnknownState,
    StaleBaselineConflict,
    RolledBackAfterFailure,
    RollbackPartialFailure
}

public sealed record StaleDriftItem(
    SettingTarget Target,
    StateValue ExpectedAtPreview,
    StateValue ObservedAtApply);

public sealed record AppliedStepRecord(
    SettingTarget Target,
    StateValue PreviousValue,
    StateValue WrittenValue,
    bool ReadbackVerified);

public sealed record RollbackStepRecord(
    SettingTarget Target,
    StateValue RestoredValue,
    bool Succeeded,
    string? Error);

public sealed record TransactionApplyResult(
    ApplyStatus Status,
    string PlanSnapshotId,
    string ProfileName,
    int AppliedCount,
    int NoOpCount,
    IReadOnlyList<AppliedStepRecord> AppliedSteps,
    IReadOnlyList<StaleDriftItem> StaleDrifts,
    IReadOnlyList<RollbackStepRecord> RollbackSteps,
    string? FailureMessage);

public sealed class TransactionalApplier
{
    private readonly IStateStore _store;

    public TransactionalApplier(IStateStore store)
    {
        _store = store ?? throw new ArgumentNullException(nameof(store));
    }

    public TransactionApplyResult Apply(ExecutionPlan plan)
    {
        ArgumentNullException.ThrowIfNull(plan);

        if (plan.BlockedCount > 0)
        {
            return new TransactionApplyResult(
                ApplyStatus.BlockedByUnknownState,
                plan.SnapshotId,
                plan.ProfileName,
                0,
                plan.NoOpCount,
                Array.Empty<AppliedStepRecord>(),
                Array.Empty<StaleDriftItem>(),
                Array.Empty<RollbackStepRecord>(),
                $"Execution blocked: {plan.BlockedCount} target(s) have Unknown current state.");
        }

        var writable = plan.Entries.Where(e => e.RequiresWrite).ToList();
        if (writable.Count == 0)
        {
            return new TransactionApplyResult(
                ApplyStatus.NoChangesNeeded,
                plan.SnapshotId,
                plan.ProfileName,
                0,
                plan.NoOpCount,
                Array.Empty<AppliedStepRecord>(),
                Array.Empty<StaleDriftItem>(),
                Array.Empty<RollbackStepRecord>(),
                null);
        }

        // Phase 1: Validate target safety & stale baseline before any mutation.
        var drifts = new List<StaleDriftItem>();
        var preCaptured = new List<(PlanDiffEntry Entry, StateValue LiveBefore)>(writable.Count);
        foreach (var entry in writable)
        {
            if (entry.Target.OperationKind == OperationKind.RegistryValue &&
                entry.Target.DeviceInstanceId.StartsWith("PCI\\", StringComparison.OrdinalIgnoreCase))
            {
                var idCheck = SafetyValidators.ValidatePciInstanceId(entry.Target.DeviceInstanceId);
                if (!idCheck.IsValid)
                {
                    return new TransactionApplyResult(
                        ApplyStatus.BlockedByUnknownState,
                        plan.SnapshotId,
                        plan.ProfileName,
                        0,
                        plan.NoOpCount,
                        Array.Empty<AppliedStepRecord>(),
                        Array.Empty<StaleDriftItem>(),
                        Array.Empty<RollbackStepRecord>(),
                        $"Unsafe target blocked before write: {idCheck.ErrorMessage}");
                }
            }

            var live = _store.Read(entry.Target);
            if (!live.Equals(entry.Current))
            {
                drifts.Add(new StaleDriftItem(entry.Target, entry.Current, live));
            }
            else
            {
                preCaptured.Add((entry, live));
            }
        }

        if (drifts.Count > 0)
        {
            return new TransactionApplyResult(
                ApplyStatus.StaleBaselineConflict,
                plan.SnapshotId,
                plan.ProfileName,
                0,
                plan.NoOpCount,
                Array.Empty<AppliedStepRecord>(),
                drifts,
                Array.Empty<RollbackStepRecord>(),
                $"Aborted before write: {drifts.Count} target(s) changed on the system after preview.");
        }

        // Phase 2: Sequential write + immediate readback verification.
        var committed = new List<AppliedStepRecord>(preCaptured.Count);
        string? failureMessage = null;

        foreach (var (entry, liveBefore) in preCaptured)
        {
            try
            {
                _store.Write(entry.Target, entry.Proposed);
                var readback = _store.Read(entry.Target);
                if (!readback.Equals(entry.Proposed))
                {
                    // Record as committed so rollback restores liveBefore!
                    committed.Add(new AppliedStepRecord(entry.Target, liveBefore, entry.Proposed, false));
                    failureMessage =
                        $"Readback verification failed for '{entry.Target.CanonicalId}': expected {entry.Proposed.FormatDisplay()}, got {readback.FormatDisplay()}.";
                    break;
                }

                committed.Add(new AppliedStepRecord(entry.Target, liveBefore, entry.Proposed, true));
            }
            catch (Exception ex)
            {
                // Attempt rollback of the partially written target too if it may have mutated.
                committed.Add(new AppliedStepRecord(entry.Target, liveBefore, entry.Proposed, false));
                failureMessage = $"Write failed for '{entry.Target.CanonicalId}': {ex.Message}";
                break;
            }
        }

        if (failureMessage is null)
        {
            return new TransactionApplyResult(
                ApplyStatus.Succeeded,
                plan.SnapshotId,
                plan.ProfileName,
                committed.Count,
                plan.NoOpCount,
                committed,
                Array.Empty<StaleDriftItem>(),
                Array.Empty<RollbackStepRecord>(),
                null);
        }

        // Phase 3: Reverse transactional rollback.
        var rollbackSteps = new List<RollbackStepRecord>(committed.Count);
        bool allRolledBack = true;

        for (int i = committed.Count - 1; i >= 0; i--)
        {
            var step = committed[i];
            try
            {
                _store.Write(step.Target, step.PreviousValue);
                var rbVerify = _store.Read(step.Target);
                if (!rbVerify.Equals(step.PreviousValue))
                {
                    allRolledBack = false;
                    rollbackSteps.Add(new RollbackStepRecord(
                        step.Target,
                        step.PreviousValue,
                        false,
                        $"Rollback readback mismatch: expected {step.PreviousValue.FormatDisplay()}, got {rbVerify.FormatDisplay()}."));
                }
                else
                {
                    rollbackSteps.Add(new RollbackStepRecord(step.Target, step.PreviousValue, true, null));
                }
            }
            catch (Exception rbEx)
            {
                allRolledBack = false;
                rollbackSteps.Add(new RollbackStepRecord(step.Target, step.PreviousValue, false, rbEx.Message));
            }
        }

        return new TransactionApplyResult(
            allRolledBack ? ApplyStatus.RolledBackAfterFailure : ApplyStatus.RollbackPartialFailure,
            plan.SnapshotId,
            plan.ProfileName,
            0,
            plan.NoOpCount,
            committed,
            Array.Empty<StaleDriftItem>(),
            rollbackSteps,
            failureMessage);
    }
}
