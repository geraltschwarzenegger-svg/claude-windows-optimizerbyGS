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

        // Phase 1: Validate target safety & stale baseline before any mutation.
        var drifts = new List<StaleDriftItem>();
        // A no-op can be a prerequisite (for example DevicePolicy for an affinity mask).
        var preCaptured = new List<(PlanDiffEntry Entry, StateValue LiveBefore)>(plan.ActualChangesCount);
        foreach (var entry in plan.Entries)
        {
            if (entry.Target.OperationKind == OperationKind.KernelReservedCpuSets)
            {
                if (entry.Target.GroupNumber != 0 ||
                    !entry.Target.DeviceInstanceId.Equals(ReservedCpuSetsCodec.CanonicalDeviceId, StringComparison.OrdinalIgnoreCase) ||
                    !entry.Target.KeyPath.Equals(ReservedCpuSetsCodec.RegistryKeyPath, StringComparison.OrdinalIgnoreCase) ||
                    !entry.Target.ValueName.Equals(ReservedCpuSetsCodec.RegistryValueName, StringComparison.OrdinalIgnoreCase))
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
                        $"Unsafe ReservedCpuSets target blocked before write: '{entry.Target.CanonicalId}'.");
                }
            }
            else if (entry.Target.OperationKind == OperationKind.DriverBaselineGuard)
            {
                if (entry.RequiresWrite)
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
                        $"DriverBaselineGuard cannot perform writes: '{entry.Target.CanonicalId}'.");
                }
            }
            else if (entry.Target.OperationKind is OperationKind.RegistryValue or OperationKind.NetworkRssValue &&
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

            var live = ReadOrUnknown(entry.Target);
            if (live.Kind == StateValueKind.Unknown || !MatchesExactly(live, entry.Current))
            {
                drifts.Add(new StaleDriftItem(entry.Target, entry.Current, live));
            }
            else if (entry.RequiresWrite)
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

        if (preCaptured.Count == 0)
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

        // Phase 2: Sequential write + immediate readback verification.
        var committed = new List<AppliedStepRecord>(preCaptured.Count);
        string? failureMessage = null;

        foreach (var (entry, liveBefore) in preCaptured)
        {
            var beforeWrite = ReadOrUnknown(entry.Target);
            if (!MatchesExactly(beforeWrite, liveBefore))
            {
                drifts.Add(new StaleDriftItem(entry.Target, liveBefore, beforeWrite));
                failureMessage = $"State changed during apply for '{entry.Target.CanonicalId}'.";
                break;
            }

            try
            {
                _store.Write(entry.Target, entry.Proposed);
                var readback = _store.Read(entry.Target);
                if (!MatchesExactly(readback, entry.Proposed))
                {
                    // A readback mismatch does not give us ownership of an unexpected value.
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

        // A later write may also affect an earlier setting or a no-op prerequisite.
        if (failureMessage is null)
        {
            foreach (var entry in plan.Entries)
            {
                var final = ReadOrUnknown(entry.Target);
                var expected = entry.RequiresWrite ? entry.Proposed : entry.Current;
                if (!MatchesExactly(final, expected))
                {
                    drifts.Add(new StaleDriftItem(entry.Target, expected, final));
                    failureMessage = $"State changed before final verification for '{entry.Target.CanonicalId}'.";
                    break;
                }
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
                var observed = _store.Read(step.Target);
                // Failed writes can leave the old value intact. A third value may
                // belong to a driver or another process, so never overwrite it.
                if (MatchesExactly(observed, step.PreviousValue))
                {
                    rollbackSteps.Add(new RollbackStepRecord(step.Target, step.PreviousValue, true, null));
                    continue;
                }
                if (!MatchesExactly(observed, step.WrittenValue))
                {
                    allRolledBack = false;
                    rollbackSteps.Add(new RollbackStepRecord(step.Target, step.PreviousValue, false,
                        $"Rollback skipped: unexpected value {observed.FormatDisplay()}."));
                    continue;
                }

                _store.Write(step.Target, step.PreviousValue);
                var rbVerify = _store.Read(step.Target);
                if (!MatchesExactly(rbVerify, step.PreviousValue))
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
            committed.Count == 0 ? ApplyStatus.StaleBaselineConflict :
                allRolledBack ? ApplyStatus.RolledBackAfterFailure : ApplyStatus.RollbackPartialFailure,
            plan.SnapshotId,
            plan.ProfileName,
            0,
            plan.NoOpCount,
            committed,
            drifts,
            rollbackSteps,
            failureMessage);
    }

    private StateValue ReadOrUnknown(SettingTarget target)
    {
        try
        {
            return _store.Read(target);
        }
        catch (Exception ex)
        {
            return StateValue.Unknown(ex.Message);
        }
    }

    // The planner compares masks numerically. A committed write or rollback
    // must also retain the exact registry representation that was requested.
    private static bool MatchesExactly(StateValue actual, StateValue expected) =>
        actual.Kind == StateValueKind.Binary && expected.Kind == StateValueKind.Binary
            ? actual.BinaryValue.AsSpan().SequenceEqual(expected.BinaryValue)
            : actual.Equals(expected);
}
