using Exovance.Core;
using Exovance.Recovery;
using Xunit;

namespace Exovance.Tests;

public sealed class RecoveryRegressionTests
{
    private const string Device = @"PCI\VEN_8086&DEV_06ED\3&11583659&0&A0";
    private static readonly SettingTarget First = new(Device, "K1", "MSISupported");
    private static readonly SettingTarget Second = new(Device, "K2", "DevicePolicy");

    [Fact]
    public void Capture_RejectsUnreadableEntryInsteadOfSavingPartialBackup()
    {
        var store = new InMemoryStateStore();
        store.Values[Second.CanonicalId] = StateValue.Unknown("Access denied");
        Assert.Throws<InvalidDataException>(() => BackupSnapshotSerializer.Capture("test", [First, Second], store));
    }

    [Fact]
    public void Restore_RejectsIncompleteValuesAndConflictingDuplicates()
    {
        var store = new InMemoryStateStore();
        store.Values[First.CanonicalId] = StateValue.Dword(1);
        var backup = BackupSnapshotSerializer.Capture("test", [First], store);
        var entry = Assert.Single(backup.Entries);
        foreach (var invalid in new[]
        {
            backup with { Entries = [entry with { DwordValue = null }] },
            backup with { Entries = [entry with { StringValue = "1" }] },
            backup with { Entries = [entry, entry with { DwordValue = 0 }] },
            backup with { SnapshotId = "bad" }
        })
        {
            Assert.Throws<InvalidDataException>(() => BackupSnapshotSerializer.BuildRestorePlan(invalid, store));
        }
        Assert.Equal(0, store.WriteCallCount);
    }

    [Fact]
    public void Restore_RetainsExactFourByteMask()
    {
        var store = new InMemoryStateStore();
        var target = new SettingTarget(Device, "K1", "AssignmentSetOverride");
        byte[] bytes = [4, 0, 0, 0];
        store.Values[target.CanonicalId] = StateValue.Binary(bytes);
        var backup = BackupSnapshotSerializer.Capture("test", [target], store);
        store.Values[target.CanonicalId] = StateValue.FromAffinityMask(4);
        var plan = BackupSnapshotSerializer.BuildRestorePlan(backup, store);
        Assert.Equal(ApplyStatus.Succeeded, new TransactionalApplier(store).Apply(plan).Status);
        Assert.Equal(bytes, store.Read(target).BinaryValue);
    }

    [Fact]
    public void LiveStore_RejectsUnboundPathsAndUnknownOperationsBeforeWindowsAccess()
    {
        var store = new WindowsLiveStateStore();
        foreach (var invalid in new[]
        {
            First,
            new SettingTarget(Device, "K1", "*RSS", OperationKind.NetworkRssValue),
            new SettingTarget(@"SWD\WINTUN\X", "K1", "DevicePolicy"),
            new SettingTarget(Device, "K1", "MSISupported", (OperationKind)99)
        })
        {
            Assert.Equal(StateValueKind.Unknown, store.Read(invalid).Kind);
        }
    }

    private static ExecutionPlan PlanWithTwoEntries(bool secondIsNoOp = false) =>
        PlanDiffEngine.Compute("test", "test", new Dictionary<string, StateValue>(),
        [
            new(First, StateValue.Dword(1), "First"),
            new(Second, secondIsNoOp ? StateValue.Absent() : StateValue.Dword(1), "Second")
        ]);

    [Fact]
    public void Apply_AbortsIfNoOpPrerequisiteDrifted()
    {
        var store = new InMemoryStateStore();
        store.Values[Second.CanonicalId] = StateValue.Dword(4);
        var result = new TransactionalApplier(store).Apply(PlanWithTwoEntries(secondIsNoOp: true));
        Assert.Equal(ApplyStatus.StaleBaselineConflict, result.Status);
        Assert.Equal(0, store.WriteCallCount);
    }

    private sealed class InterleavedStore(SettingTarget changed, SettingTarget after) : IStateStore
    {
        private readonly InMemoryStateStore _store = new();
        public StateValue Read(SettingTarget target) => _store.Read(target);
        public void Write(SettingTarget target, StateValue value)
        {
            _store.Write(target, value);
            if (target == after && value.Kind == StateValueKind.Dword)
                _store.Values[changed.CanonicalId] = StateValue.Dword(3);
        }
    }

    [Fact]
    public void Apply_RechecksUpcomingWritesAndLeavesThirdPartyChangesUntouched()
    {
        var store = new InterleavedStore(Second, First);
        var result = new TransactionalApplier(store).Apply(PlanWithTwoEntries());
        Assert.Equal(ApplyStatus.RolledBackAfterFailure, result.Status);
        Assert.Equal(StateValue.Absent(), store.Read(First));
        Assert.Equal(StateValue.Dword(3), store.Read(Second));
    }

    [Fact]
    public void Apply_FinalCheckReportsEarlierValueChangedDuringLaterWrite()
    {
        var store = new InterleavedStore(First, Second);
        var result = new TransactionalApplier(store).Apply(PlanWithTwoEntries());
        Assert.Equal(ApplyStatus.RollbackPartialFailure, result.Status);
        Assert.Equal(StateValue.Dword(3), store.Read(First));
        Assert.Equal(StateValue.Absent(), store.Read(Second));
        Assert.Contains(result.RollbackSteps, step => step.Target == First && !step.Succeeded);
    }
}
