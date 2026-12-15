using Exovance.Core;
using Exovance.Diagnostics.Cpu;
using Exovance.Optimization;
using Exovance.Recovery;
using Xunit;

namespace Exovance.Tests;

public sealed class ReservedCpuSetsTests
{
    private static CpuTopologySnapshot MakeTopology(
        int logicalCount,
        bool smt = true,
        bool customNonLinearCpuSetIds = false,
        int[]? liveRealTime = null,
        int[]? liveAllocated = null,
        int[]? liveParked = null,
        string source = "Synthetic Native API")
    {
        var rtSet = (liveRealTime ?? Array.Empty<int>()).ToHashSet();
        var allocSet = (liveAllocated ?? Array.Empty<int>()).ToHashSet();
        var parkSet = (liveParked ?? Array.Empty<int>()).ToHashSet();

        var raw = new List<RawLogicalCpuDescriptor>(logicalCount);
        for (int g = 0; g < logicalCount; g++)
        {
            int group = g / 64;
            int idx = g % 64;
            int physCore = smt ? g / 2 : g;
            uint cpuSetId = customNonLinearCpuSetIds
                ? (uint)(0x100 + ((g * 7 + 3) % 512))
                : (uint)(0x100 + g);

            var state = CpuSetState.None;
            if (rtSet.Contains(g)) state |= CpuSetState.RealTime;
            if (allocSet.Contains(g)) state |= CpuSetState.Allocated;
            if (parkSet.Contains(g)) state |= CpuSetState.Parked;

            raw.Add(new RawLogicalCpuDescriptor(
                Group: group,
                IndexInGroup: idx,
                PhysicalCoreId: physCore,
                EfficiencyClass: 0,
                L3CacheDomainId: 0,
                L3CacheBytes: 16L * 1024 * 1024,
                NumaNode: 0,
                CpuSetId: cpuSetId,
                CpuSetState: state,
                SchedulingClass: 128,
                AllocationTag: 0));
        }

        return CpuTopologyBuilder.Build(CpuVendor.Intel, $"Synthetic {logicalCount}T", raw, null, source) with { CpuSetTopologyVerified = true };
    }

    [Fact]
    public void MissingRegistryValue_DecodesCleanlyAsEmptyAndSupported()
    {
        var cpu = MakeTopology(16);
        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Absent());
        var snap = provider.Read();

        Assert.False(snap.ValueExists);
        Assert.Null(snap.OriginalValue);
        Assert.Empty(snap.LogicalProcessors);
        Assert.True(snap.IsSupported);
        Assert.False(snap.IsCorrupted);
        Assert.False(snap.RequiresRestart);
        Assert.Equal(StateValueKind.Absent, snap.RawStateKind);
    }

    [Fact]
    public void ZeroMask_DecodesZeroCpus_AndClearingDeletesRegistryValue()
    {
        var cpu = MakeTopology(16);
        var zeroBytes = new byte[8];
        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(zeroBytes));
        var snap = provider.Read();

        Assert.True(snap.ValueExists);
        Assert.True(snap.IsZeroMask);
        Assert.True(snap.IsSupported);
        Assert.Empty(snap.LogicalProcessors);

        var clearPlan = provider.BuildPlan(snap, Array.Empty<int>());
        var validation = provider.Validate(clearPlan);
        Assert.True(validation.IsValid);
        Assert.NotNull(clearPlan.ExecutionPlan);
        Assert.True(clearPlan.ExecutionPlan!.HasWork);
        Assert.Single(clearPlan.ExecutionPlan.Entries);
        Assert.Equal(PlanChangeKind.Delete, clearPlan.ExecutionPlan.Entries[0].Kind);
        Assert.Equal(StateValueKind.Absent, clearPlan.ProposedStateValue.Kind);
    }

    [Theory]
    [InlineData(0)]  // Empty 0-byte REG_BINARY
    [InlineData(1)]  // Unaligned 1 byte
    [InlineData(3)]  // Unaligned 3 bytes
    [InlineData(7)]  // Unaligned 7 bytes
    [InlineData(12)] // Unaligned 12 bytes
    [InlineData(16)] // Oversized for single-group 16T CPU
    public void CorruptedOrUnalignedBinaryLength_ForcesReadOnlyMode(int length)
    {
        var cpu = MakeTopology(16);
        var bytes = new byte[length];
        if (length > 0) bytes[0] = 0x04;
        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(bytes));

        var snap = provider.Read();
        Assert.True(snap.ValueExists);
        Assert.True(snap.IsCorrupted);
        Assert.False(snap.IsSupported);

        var plan = provider.BuildPlan(snap, [14, 15]);
        var validation = provider.Validate(plan);
        Assert.False(validation.IsValid);
        Assert.NotEmpty(validation.Errors);
    }

    [Fact]
    public void OutOfRangeBitInRegistryMask_ForcesReadOnlyAndReportsOutOfRangeBit()
    {
        var cpu = MakeTopology(8); // valid indices 0..7
        var bytes = BitConverter.GetBytes(1UL << 12); // bit 12 out of range
        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(bytes));

        var snap = provider.Read();
        Assert.True(snap.IsCorrupted);
        Assert.False(snap.IsSupported);
        Assert.Contains(12, snap.EffectiveOutOfRangeBits);
        Assert.Empty(snap.LogicalProcessors);
    }

    [Fact]
    public void UnknownRegistryTypes_ForceReadOnlyMode()
    {
        var cpu = MakeTopology(16);

        foreach (var bad in new[]
        {
            StateValue.Dword(0xC000),
            StateValue.Text("0000C000"),
            StateValue.Unknown("Unsupported registry value kind MultiString")
        })
        {
            var provider = new ReservedCpuSetsProvider(cpu, () => bad);
            var snap = provider.Read();
            Assert.False(snap.IsSupported);
            Assert.True(snap.IsCorrupted);
            Assert.NotNull(snap.Warning);

            var plan = provider.BuildPlan(snap, [14, 15]);
            Assert.False(provider.Validate(plan).IsValid);
        }
    }

    [Fact]
    public void AccessDenied_ForcesReadOnlyAndFlagsAccessDenied()
    {
        var cpu = MakeTopology(16);
        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Unknown("Access denied reading ReservedCpuSets"));

        var snap = provider.Read();
        Assert.False(snap.IsSupported);
        Assert.True(snap.IsAccessDenied);
        Assert.False(snap.IsCorrupted);
        Assert.False(provider.Validate(provider.BuildPlan(snap, [14])).IsValid);
    }

    [Theory]
    [InlineData(4, true)]
    [InlineData(6, true)]
    [InlineData(8, true)]
    [InlineData(12, true)]
    [InlineData(16, true)]
    [InlineData(24, true)]
    [InlineData(32, true)]
    [InlineData(64, true)]
    [InlineData(128, false)]
    public void TopologySizes_4Through128_EncodeDecodeAndGuardCorrectly(int logicalCount, bool expectedWritable)
    {
        var cpu = MakeTopology(logicalCount);
        int targetCpu = logicalCount - 1;
        var encoded = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([targetCpu], cpu));

        Assert.Equal(cpu.ProcessorGroupCount * 8, encoded.Length);
        var decoded = ReservedCpuSetsCodec.Decode(encoded, cpu);
        Assert.Equal([targetCpu], decoded.LogicalProcessors);
        Assert.Empty(decoded.OutOfRangeBitPositions);
        Assert.False(decoded.HasUnalignedLength);

        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Absent());
        var snap = provider.Read();
        Assert.Equal(expectedWritable, snap.IsSupported);

        var plan = provider.BuildPlan(snap, [targetCpu]);
        var validation = provider.Validate(plan);
        Assert.Equal(expectedWritable, validation.IsValid);
    }

    [Fact]
    public void MultiGroupTopology_DecodesBothGroupsAccurately_AndEnforcesReadOnly()
    {
        // 2 groups × 48 logical CPUs = 96 logical CPUs (non-64-wide group 0!)
        var raw = new List<RawLogicalCpuDescriptor>();
        for (int grp = 0; grp < 2; grp++)
        {
            for (int idx = 0; idx < 48; idx++)
            {
                int phys = grp * 24 + (idx / 2);
                raw.Add(new RawLogicalCpuDescriptor(grp, idx, phys, 0, grp, 32L * 1024 * 1024, grp, CpuSetId: (uint)(0x100 + grp * 64 + idx)));
            }
        }
        var cpu = CpuTopologyBuilder.Build(CpuVendor.Amd, "Dual-Group 96T", raw, null, "Synthetic Native API");
        Assert.True(cpu.IsMultiGroup);
        Assert.Equal(2, cpu.ProcessorGroupCount);

        // Group 0 bit 2 (GlobalIndex 2) and Group 1 bit 3 (GlobalIndex 48 + 3 = 51)
        var bytes = new byte[16];
        BitConverter.GetBytes(1UL << 2).CopyTo(bytes, 0);
        BitConverter.GetBytes(1UL << 3).CopyTo(bytes, 8);

        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(bytes));
        var snap = provider.Read();

        Assert.Equal([2, 51], snap.LogicalProcessors);
        Assert.False(snap.IsSupported); // Multi-group is strictly Read-Only
        Assert.False(snap.IsCorrupted);
        Assert.False(provider.Validate(provider.BuildPlan(snap, [2])).IsValid);
    }

    [Fact]
    public void NonMatchingCpuSetIdAndLogicalProcessorIndex_NeverConfusesIdsWithBitOffsets()
    {
        var cpu = MakeTopology(16, customNonLinearCpuSetIds: true);
        Assert.All(cpu.LogicalCpus, c => Assert.NotEqual((uint)c.GlobalIndex, c.CpuSetId));

        // Encode logical CPUs 14 and 15 (Physical Core 7)
        var encoded = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([14, 15], cpu));
        ulong mask = BitConverter.ToUInt64(encoded, 0);
        Assert.Equal((1UL << 14) | (1UL << 15), mask);

        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(encoded));
        var snap = provider.Read();
        Assert.Equal([14, 15], snap.LogicalProcessors);
        Assert.Equal([7], snap.PhysicalCoreIds);
        Assert.Empty(snap.SmtPartnerProcessors!); // Both SMT threads of core 7 are reserved -> no unreserved SMT partner

        // Reserving only thread 14 reports unreserved SMT partner 15
        var singleEncoded = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([14], cpu));
        var singleSnap = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(singleEncoded)).Read();
        Assert.Equal([14], singleSnap.LogicalProcessors);
        Assert.Equal([15], singleSnap.SmtPartnerProcessors);
    }

    [Fact]
    public void ReservingAllLogicalOrAllPhysicalCores_IsBlockedByValidation()
    {
        var cpu = MakeTopology(8, smt: true); // 4 physical cores, 8 logical threads
        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Absent());
        var snap = provider.Read();

        // All 8 logical CPUs -> blocked
        var allLogical = provider.Validate(provider.BuildPlan(snap, [0, 1, 2, 3, 4, 5, 6, 7]));
        Assert.False(allLogical.IsValid);

        // One thread from every physical core [0, 2, 4, 6] -> leaves zero fully unreserved physical cores -> blocked
        var allPhysical = provider.Validate(provider.BuildPlan(snap, [0, 2, 4, 6]));
        Assert.False(allPhysical.IsValid);

        // Valid single physical core [6, 7] -> allowed
        var validCore = provider.Validate(provider.BuildPlan(snap, [6, 7]));
        Assert.True(validCore.IsValid);

        // Asymmetric SMT (only CPU 6 without partner CPU 7) -> allowed with warning
        var asymmetric = provider.Validate(provider.BuildPlan(snap, [6]));
        Assert.True(asymmetric.IsValid);
        Assert.NotEmpty(asymmetric.Warnings);

        // CPU 0 warning
        var cpu0 = provider.Validate(provider.BuildPlan(snap, [0, 1]));
        Assert.True(cpu0.IsValid);
        Assert.Contains(cpu0.Warnings, w => w.Contains("CPU 0", StringComparison.OrdinalIgnoreCase));
    }

    [Fact]
    public void SeparatesRegistryStateFromLiveApiState_WithoutInferringRestart()
    {
        var cpu = MakeTopology(16, liveRealTime: [12, 13], liveAllocated: [12, 13], liveParked: [15]);
        // Registry asks for [14, 15], while live API still reports [12, 13] without proving a pending restart
        var bytes = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([14, 15], cpu));
        var provider = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(bytes));
        var snap = provider.Read();

        Assert.Equal([14, 15], snap.LogicalProcessors);
        Assert.Equal([12, 13], snap.LiveApiRealTimeProcessors);
        Assert.Equal([12, 13], snap.LiveApiSystemAllocatedProcessors);
        Assert.Equal([15], snap.LiveApiParkedProcessors);
        Assert.False(snap.RequiresRestart);
    }

    [Fact]
    public void TopologyChangedAfterBackup_RestoreGuardBlocksOutOfRangeReservedCpuSets()
    {
        var cpu16 = MakeTopology(16);
        var bytes16 = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([14, 15], cpu16));
        var target = ReservedCpuSetsCodec.CreateTarget();

        // Restoring onto an 8T machine (e.g., SMT disabled in BIOS) must fail validation
        var cpu8 = MakeTopology(8, smt: false);
        var restorePlan = PlanDiffEngine.Compute(
            "restore-topo-change",
            "Restore",
            new Dictionary<string, StateValue> { [target.CanonicalId] = StateValue.Absent() },
            [new PlanIntent(target, StateValue.Binary(bytes16), "Restore ReservedCpuSets")]);

        Assert.Throws<InvalidDataException>(() =>
            RestoreGuard.Check(restorePlan, Array.Empty<PciDeviceSnapshot>(), cpu8.Group0LogicalCount, cpu8));
    }

    [Fact]
    public void ConcurrentModification_WriteFailure_AndRestoreFailure_HandledSafelyWithoutDataLoss()
    {
        var cpu = MakeTopology(16);
        var target = ReservedCpuSetsCodec.CreateTarget();
        var store = new InMemoryStateStore();
        var provider = new ReservedCpuSetsProvider(cpu, () => store.Read(target));

        var initialSnap = provider.Read();
        var plan = Assert.IsType<ExecutionPlan>(provider.BuildPlan(initialSnap, [14, 15]).ExecutionPlan);

        // 1. Concurrent external modification before Apply -> StaleBaselineConflict, original external bytes preserved
        var externalBytes = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([12, 13], cpu));
        store.Write(target, StateValue.Binary(externalBytes));

        var staleResult = new TransactionalApplier(store).Apply(plan);
        Assert.Equal(ApplyStatus.StaleBaselineConflict, staleResult.Status);
        Assert.Equal(externalBytes, store.Read(target).BinaryValue);

        // 2. Write failure during Apply -> RolledBackAfterFailure, previous state intact
        var failingStore = new FaultInjectingStateStore(store, failOnWriteCount: 1);
        var freshProvider = new ReservedCpuSetsProvider(cpu, () => failingStore.Read(target));
        var freshPlan = Assert.IsType<ExecutionPlan>(freshProvider.BuildPlan(freshProvider.Read(), [14, 15]).ExecutionPlan);

        var writeFailResult = new TransactionalApplier(failingStore).Apply(freshPlan);
        Assert.Equal(ApplyStatus.RolledBackAfterFailure, writeFailResult.Status);
        Assert.Equal(externalBytes, store.Read(target).BinaryValue);

        // 3. Restore failure (simulated verification mismatch + rollback write failure) -> RollbackPartialFailure
        var rollbackFailStore = new FaultInjectingStateStore(store, failOnReadAfterWrite: true, failOnRollback: true);
        var rbProvider = new ReservedCpuSetsProvider(cpu, () => rollbackFailStore.Read(target));
        var rbPlan = Assert.IsType<ExecutionPlan>(rbProvider.BuildPlan(rbProvider.Read(), [14, 15]).ExecutionPlan);

        var rbResult = new TransactionalApplier(rollbackFailStore).Apply(rbPlan);
        Assert.Equal(ApplyStatus.RollbackPartialFailure, rbResult.Status);
    }

    [Fact]
    public void StandardCompactCompetitive_NeverModifyReservedCpuSets()
    {
        var cpu = MakeTopology(16);
        var bytes = Assert.IsType<byte[]>(ReservedCpuSetsCodec.Encode([14, 15], cpu));
        var reservedSnap = new ReservedCpuSetsProvider(cpu, () => StateValue.Binary(bytes)).Read();

        var devices = new PciDeviceSnapshot[]
        {
            new(@"PCI\VEN_10DE&DEV_2882\4&1&0&0000", "RTX 4060", DeviceCategory.Gpu, GpuClass.Discrete,
                0x10DE, 0x2882, new(0, 1, 0, 0), MsiCapability.Msi, true, null, 32, true, [1], 0, null,
                IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Unknown),
            new(@"PCI\VEN_8086&DEV_06ED\3&1&0&A0", "Intel USB 3.2 xHCI", DeviceCategory.UsbXhci, GpuClass.Unknown,
                0x8086, 0x06ED, new(0, 0, 20, 0), MsiCapability.Msi, true, null, 8, true, [2], 0, null,
                IrqPolicy.MachineDefault, IrqPriority.Normal, PowerSavingSupportState.Disabled)
        };

        var planner = new UnifiedOptimizationPlanner();
        foreach (var profile in new[] { OptimizationProfile.Standard, OptimizationProfile.Compact, OptimizationProfile.Competitive })
        {
            var res = planner.BuildPlan("s-res", profile, cpu, devices, new Dictionary<string, StateValue>(), reservedSnap);
            Assert.DoesNotContain(res.ExecutionPlan.Entries, e => e.Target.OperationKind == OperationKind.KernelReservedCpuSets);
            // Auto-planner avoids reserved CPUs 14, 15 when plenty of unreserved cores exist
            Assert.DoesNotContain(res.Decisions.SelectMany(d => d.AssignedLogicalCpus), c => c is 14 or 15);
        }
    }

    private sealed class FaultInjectingStateStore : IStateStore
    {
        private readonly InMemoryStateStore _inner;
        private readonly int _failOnWriteCount;
        private readonly bool _failOnReadAfterWrite;
        private readonly bool _failOnRollback;
        private int _writeCount;

        public FaultInjectingStateStore(
            InMemoryStateStore inner,
            int failOnWriteCount = -1,
            bool failOnReadAfterWrite = false,
            bool failOnRollback = false)
        {
            _inner = inner;
            _failOnWriteCount = failOnWriteCount;
            _failOnReadAfterWrite = failOnReadAfterWrite;
            _failOnRollback = failOnRollback;
        }

        public StateValue Read(SettingTarget target)
        {
            if (_failOnReadAfterWrite && _writeCount == 1)
            {
                return StateValue.Binary(new byte[8]);
            }
            return _inner.Read(target);
        }

        public void Write(SettingTarget target, StateValue value)
        {
            _writeCount++;
            if (_writeCount == _failOnWriteCount)
            {
                throw new UnauthorizedAccessException("Simulated write failure");
            }
            if (_failOnRollback && _writeCount >= 2)
            {
                throw new IOException("Simulated rollback restore failure");
            }
            _inner.Write(target, value);
        }
    }

    [Theory]
    [InlineData(true)]
    [InlineData(false)]
    public void ReadOnlyTopology_BlocksApplyAndRestoreIncludingDelete(bool fallback)
    {
        var cpu = MakeTopology(16) with
        {
            CpuSetTopologyVerified = fallback,
            TopologySource = fallback ? "Environment.ProcessorCount fallback" : "GetLogicalProcessorInformationEx"
        };
        foreach (bool clear in new[] { false, true })
        {
            var provider = new ReservedCpuSetsProvider(cpu, () => clear
                ? StateValue.Binary(BitConverter.GetBytes(4UL)) : StateValue.Absent());
            var snap = provider.Read();
            var plan = provider.BuildPlan(snap, clear ? [] : [2]);
            Assert.False(snap.IsSupported);
            Assert.False(snap.RequiresRestart);
            Assert.False(provider.Validate(plan).IsValid);
            Assert.Throws<InvalidDataException>(() => RestoreGuard.Check(plan.ExecutionPlan!, [], 16, cpu));
        }
    }

    [Fact]
    public void InvalidMappingsAndUnknownReadsNeverBecomeWritableOrAbsent()
    {
        var cpu = MakeTopology(16);
        var duplicate = cpu with { LogicalCpus = cpu.LogicalCpus.Select(c => c with { CpuSetId = 42 }).ToArray() };
        Assert.False(ReservedCpuSetsGuard.CanEdit(duplicate));
        Assert.False(ReservedCpuSetsGuard.CanEdit(cpu with { TotalLogicalCount = 15 }));
        var snapshot = ReservedCpuSetsProvider.BuildSnapshot(cpu, StateValue.Unknown("Access denied"));
        Assert.Equal(StateValueKind.Unknown, snapshot.ToRegistryStateValue().Kind);
        Assert.Equal("<Unknown>", snapshot.RawHexDisplay);
        var provider = new ReservedCpuSetsProvider(cpu, StateValue.Absent);
        var valid = provider.BuildPlan(provider.Read(), [2,3]).ExecutionPlan!;
        RestoreGuard.Check(valid, [], 16, cpu);
        Assert.Throws<InvalidDataException>(() => RestoreGuard.Check(valid, [], 16));
        var all = provider.BuildPlan(provider.Read(), [0,2,4,6,8,10,12,14]).ExecutionPlan!;
        Assert.Throws<InvalidDataException>(() => RestoreGuard.Check(all, [], 16, cpu));
    }
}
