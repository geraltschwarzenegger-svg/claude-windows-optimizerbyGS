# Graph Report - Exovance-DeviceTweaker  (2026-12-21)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1692 nodes · 5320 edges · 71 communities (56 shown, 15 thin omitted)
- Extraction: 81% EXTRACTED · 19% INFERRED · 0% AMBIGUOUS · INFERRED: 999 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `84f19c02`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Community 0
- Community 1
- Community 2
- Community 3
- Community 4
- Community 5
- Community 6
- Community 7
- Community 8
- Community 9
- Community 10
- Community 11
- Community 12
- Community 13
- Community 14
- Community 15
- Community 16
- Community 17
- Community 18
- Community 19
- Community 20
- Community 21
- Community 22
- Community 23
- Community 24
- Community 25
- Community 26
- Community 27
- Community 28
- Community 29
- Community 30
- Community 31
- Community 32
- Community 33
- Community 34
- Community 35
- Community 36
- Community 37
- Community 38
- Community 39
- Community 40
- Community 41
- Community 42
- Community 43
- Community 44
- Community 45
- Community 46
- Community 47
- Community 48
- Community 49
- Community 50
- Community 52
- Community 53
- Community 54
- Community 55
- Community 57
- Community 58
- Community 59
- Community 60
- Community 61
- Community 62
- Community 63
- Community 64
- Community 65
- Community 66
- Community 67
- Community 68
- Community 69

## God Nodes (most connected - your core abstractions)
1. `DpiTheme` - 121 edges
2. `MainForm` - 108 edges
3. `StateValue` - 68 edges
4. `Exovance.Core` - 67 edges
5. `SettingTarget` - 58 edges
6. `PciDeviceSnapshot` - 55 edges
7. `DeviceCardControl` - 53 edges
8. `CpuTopologySnapshot` - 46 edges
9. `NativeCfgMgrAndUsbApi` - 41 edges
10. `CoreMapControl` - 39 edges

## Surprising Connections (you probably didn't know these)
- `NetworkAdapterSnapshot` --references--> `IrqPolicy`  [EXTRACTED]
  src/Exovance.Core/RawInputAndNetworkModels.cs → src/Exovance.Core/DeviceModels.cs
- `NetworkAdapterSnapshot` --references--> `IrqPriority`  [EXTRACTED]
  src/Exovance.Core/RawInputAndNetworkModels.cs → src/Exovance.Core/DeviceModels.cs
- `NetworkAdapterSnapshot` --references--> `MsiCapability`  [EXTRACTED]
  src/Exovance.Core/RawInputAndNetworkModels.cs → src/Exovance.Core/DeviceModels.cs
- `NetworkAdapterSnapshot` --references--> `PowerSavingSupportState`  [EXTRACTED]
  src/Exovance.Core/RawInputAndNetworkModels.cs → src/Exovance.Core/DeviceModels.cs
- `NetworkAdapterSnapshot` --references--> `DeviceDriverDetails`  [EXTRACTED]
  src/Exovance.Core/RawInputAndNetworkModels.cs → src/Exovance.Core/DriverAwarenessModels.cs

## Import Cycles
- None detected.

## Communities (71 total, 15 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.05
Nodes (36): CpuVendor, Amd, Intel, Unknown, NetworkAdapterSnapshot, NetworkDriverModel, LegacyNdis, Ndis6 (+28 more)

### Community 1 - "Community 1"
Cohesion: 0.05
Nodes (25): Exovance.Diagnostics.Irq, Exovance.UI, Exovance.Core, Exovance.Diagnostics.Network, Exovance.Diagnostics.RawInput, Exovance.Windows, Exovance.Diagnostics.Drivers, Exovance.Diagnostics.Cpu (+17 more)

### Community 2 - "Community 2"
Cohesion: 0.03
Nodes (60): DpiTheme, AccentFill, AccentFillHover, AccentOnPrimaryText, AccentPrimary, AccentPrimaryDim, AccentSecondary, BgCard (+52 more)

### Community 3 - "Community 3"
Cohesion: 0.08
Nodes (18): UsbDeviceRole, Audio, AudioDuplex, Bluetooth, Camera, GameController, GamingDongle, Hub (+10 more)

### Community 4 - "Community 4"
Cohesion: 0.08
Nodes (17): IrqPriority, High, Low, Normal, Undefined, DeviceCardRegressionTests, DeviceCardControl, Device (+9 more)

### Community 5 - "Community 5"
Cohesion: 0.14
Nodes (3): CoreMapCellSummary, HasAnyWarning, CoreMapControl

### Community 6 - "Community 6"
Cohesion: 0.06
Nodes (10): IrqPolicy, AllCloseProcessors, AllProcessorsInMachine, MachineDefault, OneCloseProcessor, SpecifiedProcessors, SpreadMessagesAcrossAllProcessors, DarkPopupListBox (+2 more)

### Community 7 - "Community 7"
Cohesion: 0.12
Nodes (6): MsiCapability, Msi, MsiX, None, NativeCfgMgrAndUsbApi, DevNodeDescendantInfo

### Community 8 - "Community 8"
Cohesion: 0.10
Nodes (7): DoubleBufferedPanel, ExovanceDarkScrollPanel, MainForm, SelectedProfile, CanEditReservation, HasPendingReservation, SelectedCoreMapMode

### Community 9 - "Community 9"
Cohesion: 0.09
Nodes (24): CoreMapAnalyzer, CoreMapCpuTelemetry, CoreMapDeviceAssignment, CoreMapIssue, CoreMapIssueSeverity, Critical, Info, Warning (+16 more)

### Community 10 - "Community 10"
Cohesion: 0.09
Nodes (11): ExovanceDarkListView, ColumnCollection, ColumnDef, Text, Width, Columns, HeaderHeight, ItemCollection (+3 more)

### Community 12 - "Community 12"
Cohesion: 0.08
Nodes (10): ExovanceButton, ChipAccent, IsActiveChip, Variant, ExovanceButtonVariant, FilterChip, PrimaryAccent, Secondary (+2 more)

### Community 13 - "Community 13"
Cohesion: 0.13
Nodes (3): NativeUserAndDpiApi, NativeMsg, RawInputDevice

### Community 14 - "Community 14"
Cohesion: 0.09
Nodes (22): CcdDomainInfo, CoreTier, EfficiencyLowPower, EfficiencyRing, Homogeneous, Performance, CpuSetState, Allocated (+14 more)

### Community 15 - "Community 15"
Cohesion: 0.08
Nodes (15): IRawInputMonitor, IsRunning, RawInputMonitorWorker, IsRunning, TrackedDevice, BoundXhciInstanceId, BoundXhciName, DevicePath (+7 more)

### Community 16 - "Community 16"
Cohesion: 0.14
Nodes (12): ReservedCpuSetValidationResult, AuditFinding, AutoAuditEngine, AutoAuditReport, DeviceAllocationDecision, IOptimizationPlanner, OptimizationPlanResult, OptimizationProfile (+4 more)

### Community 17 - "Community 17"
Cohesion: 0.10
Nodes (19): UsbEndpointNode, HasDescriptorError, KnownPortNumber, VidPid, XhciControllerOrigin, ChipsetPch, CpuDirect, DiscreteAddIn (+11 more)

### Community 19 - "Community 19"
Cohesion: 0.21
Nodes (5): InterruptAccumulator, CpuCounter, CpuSliceCounter, MutableSecondBucket, InterruptTracePercentilesTests

### Community 20 - "Community 20"
Cohesion: 0.08
Nodes (23): DeviceCategory, Audio, Gpu, Network, Other, Storage, UsbXhci, GpuClass (+15 more)

### Community 21 - "Community 21"
Cohesion: 0.11
Nodes (11): CoreMapAccessibleObject, CoreTileAccessibleObject, Bounds, Name, Role, CpuCellAccessibleObject, Bounds, Name (+3 more)

### Community 22 - "Community 22"
Cohesion: 0.19
Nodes (6): DriverSignatureVerification, NativeDriverSignatureApi, CatalogInfo, WinTrustCatalogInfo, WinTrustData, WinTrustFileInfo

### Community 23 - "Community 23"
Cohesion: 0.11
Nodes (16): PollingRateTier, Hz1000, Hz125, Hz2000, Hz250, Hz4000, Hz500, Hz8000 (+8 more)

### Community 24 - "Community 24"
Cohesion: 0.13
Nodes (9): StateValue, BinaryValue, DwordValue, Kind, QwordValue, StringValue, UnknownReason, CountingStateStore (+1 more)

### Community 25 - "Community 25"
Cohesion: 0.22
Nodes (6): UsbTopologySnapshot, HardwareSystemSnapshot, IHardwareSystemScanner, CountingScanner, Calls, FakeScanner

### Community 26 - "Community 26"
Cohesion: 0.18
Nodes (10): CpuInterruptSlice, CpuInterruptSummary, DriverInterruptDetail, InterruptSummary, InterruptTraceResult, HasLoss, PhysicalCoreInterruptSummary, TraceBucket (+2 more)

### Community 27 - "Community 27"
Cohesion: 0.09
Nodes (20): ExecutionPlan, ActualChangesCount, BlockedCount, HasWork, NoOpCount, OperationKind, DriverBaselineGuard, KernelReservedCpuSets (+12 more)

### Community 28 - "Community 28"
Cohesion: 0.13
Nodes (9): ExovanceToggle, Checked, OffText, OnText, UnavailableText, PlanDiffPreviewDialog, ApplyResult, BackupRequired (+1 more)

### Community 29 - "Community 29"
Cohesion: 0.09
Nodes (19): UsbConnectionStatus, DeviceCausedOvercurrent, DeviceConnected, DeviceEnumerating, DeviceFailedEnumeration, DeviceGeneralFailure, DeviceHubNestedTooDeeply, DeviceInLegacyHub (+11 more)

### Community 30 - "Community 30"
Cohesion: 0.19
Nodes (3): BackupEntryDto, BackupSnapshotDocument, BackupSnapshotSerializer

### Community 31 - "Community 31"
Cohesion: 0.20
Nodes (9): IStateStore, TransactionalApplier, InMemoryStateStore, CorruptReadbackTargetId, FailWriteTargetId, Values, WriteCallCount, FaultInjectingStateStore (+1 more)

### Community 32 - "Community 32"
Cohesion: 0.17
Nodes (9): SettingTarget, CanonicalId, DeviceInstanceId, GroupNumber, KeyPath, OperationKind, ValueName, WindowsLiveStateStore (+1 more)

### Community 34 - "Community 34"
Cohesion: 0.15
Nodes (7): LatencyStatistics, StreamingLatencyHistogram, Count, IsApproximate, MaxUs, PeakCpu, TotalUs

### Community 35 - "Community 35"
Cohesion: 0.13
Nodes (11): UsbNegotiatedSpeed, FullSpeed12Mbps, HighSpeed480Mbps, LowSpeed, SuperSpeed5Gbps, SuperSpeedPlus10Gbps, SuperSpeedPlus20Gbps, Unknown (+3 more)

### Community 36 - "Community 36"
Cohesion: 0.28
Nodes (3): PlanIntent, ManualPlanBuildResult, PlanDiffAndRecoveryTests

### Community 37 - "Community 37"
Cohesion: 0.20
Nodes (3): InterruptTrace, KernelModuleResolver, StopSessionStats

### Community 38 - "Community 38"
Cohesion: 0.20
Nodes (4): DpiLayoutAndResourceStabilityTests, CpuAffinityGridControl, AffinityMask, PreferredCompactWidth

### Community 39 - "Community 39"
Cohesion: 0.26
Nodes (3): SafetyValidators, ValidationResult, RestoreGuard

### Community 40 - "Community 40"
Cohesion: 0.20
Nodes (11): AppliedStepRecord, ApplyStatus, BlockedByUnknownState, NoChangesNeeded, RollbackPartialFailure, RolledBackAfterFailure, StaleBaselineConflict, Succeeded (+3 more)

### Community 41 - "Community 41"
Cohesion: 0.19
Nodes (4): NativeUsbHotplugWatcher, CmNotifyCallback, CmNotifyFilterDeviceInterface, IsActive

### Community 43 - "Community 43"
Cohesion: 0.18
Nodes (5): INetworkDriverInspector, LiveRssDiagnostic, HasLiveValues, IsOperational, WindowsNetworkDriverInspector

### Community 44 - "Community 44"
Cohesion: 0.17
Nodes (10): IReservedCpuSetsProvider, ReservedCpuSetPlan, ReservedCpuSetSnapshot, EffectiveLiveAllocated, EffectiveLiveParked, EffectiveLiveRealTime, EffectiveOutOfRangeBits, EffectivePhysicalCoreIds (+2 more)

### Community 45 - "Community 45"
Cohesion: 0.25
Nodes (4): LiveIrqAllocation, Evidence, LiveIrqResourceParser, DeviceScanRegressionTests

### Community 46 - "Community 46"
Cohesion: 0.23
Nodes (5): UiLanguage, En, Ru, UiStrings, XhciVisualCardControl

### Community 47 - "Community 47"
Cohesion: 0.36
Nodes (14): Microsoft.Diagnostics.Tracing.TraceEvent (3.2.6), Microsoft.NET.Test.Sdk (17.13.0), System.Diagnostics.EventLog (10.0.0), System.Management (10.0.0), xunit (2.9.3), xunit.runner.visualstudio (3.0.2), Exovance.Core, Exovance.Diagnostics (+6 more)

### Community 48 - "Community 48"
Cohesion: 0.20
Nodes (6): CpuTopologySnapshot, Group0Cpus, PreferredGamingCcd, ReservedCpuSetDecodeResult, ReservedCpuSetsCodec, ReservedCpuSetsGuard

### Community 49 - "Community 49"
Cohesion: 0.29
Nodes (4): DeviceDriverDetails, HasPackageSysVersionMismatch, DeviceDriverInspector, WmiSignedDriverRecord

### Community 50 - "Community 50"
Cohesion: 0.24
Nodes (4): ICpuTopologyProvider, IUsbTopologyProvider, WindowsHardwareSystemScanner, Program

### Community 52 - "Community 52"
Cohesion: 0.47
Nodes (3): CimRssQueryResult, RawCimRssRecord, Version004Tests

### Community 53 - "Community 53"
Cohesion: 0.22
Nodes (3): ChangeHistory, ChangeRecord, PendingRestart

### Community 54 - "Community 54"
Cohesion: 0.15
Nodes (13): Symbol, Audio, Brand, Cpu, Devices, Gpu, Mouse, Network (+5 more)

### Community 55 - "Community 55"
Cohesion: 0.41
Nodes (3): PnpUsbDeviceMetadata, RawUsbHubProbe, RawUsbPortProbe

### Community 57 - "Community 57"
Cohesion: 0.38
Nodes (3): RawInputDeviceTelemetry, RawInputSnapshot, XhciLiveTelemetryMerger

### Community 58 - "Community 58"
Cohesion: 0.18
Nodes (11): LiveRssDiagnosticCode, AccessDenied, AdapterNotMatched, CimUnavailable, EmptyResponse, MissingSource, OkOperational, OkSystemOrRegistryStore (+3 more)

### Community 59 - "Community 59"
Cohesion: 0.44
Nodes (3): DevPropKey, NativeSetupApi, SpDeviceInterfaceData

### Community 60 - "Community 60"
Cohesion: 0.20
Nodes (9): DriverSignatureStatus, FileMissing, InvalidOrUntrusted, NotSigned, PnpReportedSigned, Unavailable, Unknown, ValidCatalog (+1 more)

### Community 68 - "Community 68"
Cohesion: 0.40
Nodes (5): PowerSavingSupportState, Disabled, Enabled, Unknown, Unsupported

## Knowledge Gaps
- **350 isolated node(s):** `Amd`, `Intel`, `Unknown`, `LegacyNdis`, `Ndis6` (+345 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 421 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **15 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MainForm` connect `Community 8` to `Community 0`, `Community 1`, `Community 2`, `Community 4`, `Community 5`, `Community 6`, `Community 7`, `Community 9`, `Community 10`, `Community 11`, `Community 12`, `Community 15`, `Community 16`, `Community 20`, `Community 25`, `Community 26`, `Community 30`, `Community 31`, `Community 41`, `Community 42`, `Community 46`, `Community 48`, `Community 50`, `Community 51`, `Community 53`, `Community 56`, `Community 57`, `Community 62`?**
  _High betweenness centrality (0.150) - this node is a cross-community bridge._
- **Are the 23 inferred relationships involving `DpiTheme` (e.g. with `CoreMap2AndRecoveryV003Tests.CoreMap2_AllEightModesRenderCleanlyAcrossDpiScalesAndResolutions()` and `CoreMap2AndRecoveryV003Tests.DiagnosticsWindow_AndRestartPrompt_ConstructScaleAndDefaultSafely()`) actually correct?**
  _`DpiTheme` has 23 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Amd`, `Intel`, `Unknown` to the rest of the system?**
  _350 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.05461817272840895 - nodes in this community are weakly interconnected._
- **Why does `DpiTheme` connect `Community 2` to `Community 0`, `Community 1`, `Community 4`, `Community 5`, `Community 38`, `Community 6`, `Community 8`, `Community 9`, `Community 10`, `Community 11`, `Community 12`, `Community 42`, `Community 46`, `Community 15`, `Community 20`, `Community 56`, `Community 25`, `Community 28`?**
  _High betweenness centrality (0.127) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `MainForm` (e.g. with `DesktopRegressionTests.EmptySearchKeepsAValidFontAfterPaletteChanges()` and `DesktopRegressionTests.Refresh_PreservesStagedReservationUntilDiscarded()`) actually correct?**
  _`MainForm` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.051544791181493556 - nodes in this community are weakly interconnected._
