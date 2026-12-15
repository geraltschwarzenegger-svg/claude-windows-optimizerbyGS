using Exovance.Core;
using Exovance.Recovery;
using Xunit;

namespace Exovance.Tests;

internal sealed class InMemoryStateStore : IStateStore
{
    public Dictionary<string, StateValue> Values { get; } = new(StringComparer.Ordinal);
    public string? FailWriteTargetId { get; set; }
    public string? CorruptReadbackTargetId { get; set; }
    public int WriteCallCount { get; private set; }

    public StateValue Read(SettingTarget target)
    {
        return Values.TryGetValue(target.CanonicalId, out var val) ? val : StateValue.Absent();
    }

    public void Write(SettingTarget target, StateValue value)
    {
        WriteCallCount++;
        if (FailWriteTargetId is not null && target.CanonicalId == FailWriteTargetId && value.Kind != StateValueKind.Absent)
        {
            throw new IOException("Simulated registry write fault.");
        }

        if (CorruptReadbackTargetId is not null && target.CanonicalId == CorruptReadbackTargetId && value.Kind == StateValueKind.Dword && value.DwordValue == 1)
        {
            Values[target.CanonicalId] = StateValue.Dword(99);
            return;
        }

        if (value.Kind == StateValueKind.Absent)
        {
            Values.Remove(target.CanonicalId);
        }
        else
        {
            Values[target.CanonicalId] = value;
        }
    }
}

public sealed class PlanDiffAndRecoveryTests
{
    [Fact]
    public void StateValue_DistinguishesAbsentFromDwordZero_AndCanonicalizesMasks()
    {
        Assert.NotEqual(StateValue.Absent(), StateValue.Dword(0));
        Assert.NotEqual(StateValue.Absent(), StateValue.Unknown("denied"));

        // 4-byte LE mask 0x04 == 8-byte LE mask 0x04
        var mask4 = StateValue.Binary([0x04, 0x00, 0x00, 0x00]);
        var mask8 = StateValue.FromAffinityMask(0x04UL);
        Assert.Equal(mask4, mask8);
        Assert.Equal(0x04UL, mask4.TryAsAffinityMask());
    }

    [Fact]
    public void PlanDiff_PreservesReason_AndReportsZeroWritesWhenAligned()
    {
        var t = new SettingTarget(
            @"PCI\VEN_8086&DEV_06ED&SUBSYS_50071458&REV_00\3&11583659&0&A0",
            @"SYSTEM\CurrentControlSet\Enum\PCI\VEN_8086&DEV_06ED&SUBSYS_50071458&REV_00\3&11583659&0&A0\Device Parameters\Interrupt Management\MessageSignaledInterruptProperties",
            "MSISupported");

        var current = new Dictionary<string, StateValue> { [t.CanonicalId] = StateValue.Dword(1) };
        var plan = PlanDiffEngine.Compute("snap-1", "Standard", current,
            [new PlanIntent(t, StateValue.Dword(1), "Keep MSI enabled on xHCI.")]);

        Assert.False(plan.HasWork);
        Assert.Equal(0, plan.ActualChangesCount);
        Assert.Equal(1, plan.NoOpCount);
        Assert.Equal("Keep MSI enabled on xHCI.", plan.Entries[0].Reason);
    }

    [Fact]
    public void SafetyValidators_RejectsClassicMsi32_AndBlocksDisablingMsiOnMsiOnlyHardware()
    {
        Assert.True(SafetyValidators.ValidateMsiRequest(true, 16, MsiCapability.Msi, 32, true).IsValid);
        Assert.True(SafetyValidators.ValidateMsiRequest(true, 32, MsiCapability.MsiX, 32, true).IsValid);
        Assert.False(SafetyValidators.ValidateMsiRequest(true, 32, MsiCapability.Msi, 32, supportsIntx: true).IsValid);
        Assert.False(SafetyValidators.ValidateMsiRequest(true, 3, MsiCapability.Msi, 32, supportsIntx: true).IsValid);
        Assert.False(SafetyValidators.ValidateMsiRequest(false, null, MsiCapability.MsiX, 16, supportsIntx: false).IsValid);
        Assert.False(SafetyValidators.ValidatePciInstanceId(@"PCI\VEN_8086&DEV_06ED\..\BAD").IsValid);

        var hybridRss = SafetyValidators.ValidateRssConfiguration(2, 5, 2, 2, 16, rssProfile: null, isHybridCpu: true);
        Assert.True(hybridRss.IsValid);
        Assert.Contains("*RSSProfile=4", hybridRss.WarningMessage);
    }

    [Fact]
    public void TransactionalApplier_AbortsBeforeWriteOnStaleBaseline()
    {
        var store = new InMemoryStateStore();
        var t = new SettingTarget(@"PCI\VEN_8086&DEV_06ED\3&11583659&0&A0", "K1", "MSISupported");
        store.Values[t.CanonicalId] = StateValue.Dword(0);

        var plan = PlanDiffEngine.Compute("snap-stale", "Standard",
            new Dictionary<string, StateValue> { [t.CanonicalId] = StateValue.Dword(0) },
            [new PlanIntent(t, StateValue.Dword(1), "Enable MSI")]);

        // External mutation happens between preview and apply
        store.Values[t.CanonicalId] = StateValue.Dword(1);

        var result = new TransactionalApplier(store).Apply(plan);
        Assert.Equal(ApplyStatus.StaleBaselineConflict, result.Status);
        Assert.Equal(0, store.WriteCallCount);
        Assert.Single(result.StaleDrifts);
    }

    [Fact]
    public void TransactionalApplier_RollsBackAllPriorDevicesOnMidApplyFailure()
    {
        var store = new InMemoryStateStore();
        var t1 = new SettingTarget(@"PCI\VEN_8086&DEV_06ED\3&11583659&0&A0", "K1", "MSISupported");
        var t2 = new SettingTarget(@"PCI\VEN_10EC&DEV_8168\4&12345&0&00E0", "K2", "MSISupported");
        var t3 = new SettingTarget(@"PCI\VEN_10DE&DEV_2882\4&99999&0&0008", "K3", "MSISupported");

        store.Values[t1.CanonicalId] = StateValue.Dword(0);
        store.Values[t2.CanonicalId] = StateValue.Dword(0);
        store.FailWriteTargetId = t3.CanonicalId;

        var current = new Dictionary<string, StateValue>
        {
            [t1.CanonicalId] = StateValue.Dword(0),
            [t2.CanonicalId] = StateValue.Dword(0),
            [t3.CanonicalId] = StateValue.Absent()
        };

        var plan = PlanDiffEngine.Compute("snap-rb", "Standard", current,
        [
            new PlanIntent(t1, StateValue.Dword(1), "Enable MSI 1"),
            new PlanIntent(t2, StateValue.Dword(1), "Enable MSI 2"),
            new PlanIntent(t3, StateValue.Dword(1), "Enable MSI 3")
        ]);

        var result = new TransactionalApplier(store).Apply(plan);
        Assert.Equal(ApplyStatus.RolledBackAfterFailure, result.Status);
        Assert.Equal(StateValue.Dword(0), store.Read(t1));
        Assert.Equal(StateValue.Dword(0), store.Read(t2));
        Assert.Equal(StateValue.Absent(), store.Read(t3));
    }

    [Fact]
    public void BackupAndRestore_RoundTripRestoresExactPreviousState()
    {
        var store = new InMemoryStateStore();
        var t1 = new SettingTarget(@"PCI\VEN_8086&DEV_06ED\3&11583659&0&A0", "K1", "AssignmentSetOverride");
        store.Values[t1.CanonicalId] = StateValue.FromAffinityMask(0x4UL);

        var backup = BackupSnapshotSerializer.Capture("Pre-Test", [t1], store);
        var json = BackupSnapshotSerializer.Serialize(backup);
        var loaded = BackupSnapshotSerializer.Deserialize(json);

        // Mutate live state
        store.Write(t1, StateValue.FromAffinityMask(0x10UL));
        Assert.Equal(StateValue.FromAffinityMask(0x10UL), store.Read(t1));

        var restorePlan = BackupSnapshotSerializer.BuildRestorePlan(loaded, store);
        var applyRes = new TransactionalApplier(store).Apply(restorePlan);
        Assert.Equal(ApplyStatus.Succeeded, applyRes.Status);
        Assert.Equal(StateValue.FromAffinityMask(0x4UL), store.Read(t1));
    }
}
