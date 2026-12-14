# Exovance Device Tweaker — Deep Audit Baseline & Architecture Plan

- **Baseline Commit:** `0bae31ab` (`geraltschwarzenegger-svg/claude-windows-optimizerbyGS`)
- **Scope Boundary:** Exclusively inside `DEVICE-TWEAKER-V2/`. Original `DEVICE-TWEAKER/`, main `Exovance.exe`, `EXOVANCE-RUST`, power plans, and root workflows remain untouched.
- **Safety Invariants:** 100% pure user-mode (ZERO KDU, ZERO BYOVD, ZERO kernel drivers, ZERO RW-Everything); ZERO copying of third-party GPLv3 code/assets/styles; ZERO writes to live host registry/WMI/drivers during tests.

## 1. Baseline Test Verification (`0bae31ab`)

Executed read-only against fresh snapshot:

| Test Suite | Result |
|---|---|
| `tests/Test-DeviceTweakerV2.ps1` | **120 / 120 PASS** |
| `tests/Test-DeviceTweakerUI.ps1` | **7 / 7 PASS** |
| `tests/Test-DeviceLogs.ps1` | **20 / 20 PASS** |
| `DEVICE-TWEAKER-V2/tests/Test-DeviceTweaker25.ps1` | **29 / 29 PASS** |
| **Total** | **176 / 176 PASS** |

## 2. Confirmed Exovance 2.5 Gaps & Defects Fixed by `.NET 10` Architecture

1. **DPI & UI:**
   - Process awareness used `-5` (`UNAWARE_GDISCALED`) instead of `-4` (`PER_MONITOR_AWARE_V2`), with no `DpiChanged` rebuild.
   - `1ms` WinForms timer (`cppcAltPollTimer`) polled `IsAltDown()` continuously on UI thread.
   - Synchronous UI-thread `Update-ExovanceLiveIrq` and registry apply operations.
   - Confirmed GDI/Form disposal leaks (`FitStatusControls`, `Show-DarkMessageBox`, `CreateFontCache`, `SelectionChanged`).
2. **CPU Topology & GPU Detection:**
   - `Test-ExovanceIntegratedGpu` misclassified Intel Arc iGPUs (Meteor/Arrow/Lunar Lake) as discrete and missed AMD Radeon 610M/680M/780M/890M.
   - Single-CCD Auto/Alternate assigned only one shared GPU pair across multiple GPUs.
   - Multi-CCD (`>2` CCD) merged dies `1..N` and summed L3 cache, distorting V-Cache CCD selection.
   - CPPC XML parser used positional node indices without completeness guard and skipped Intel unconditionally.
   - Multi-group (`>64` logical CPUs) blocked app launch instead of enabling Group-0 interactive inspection + full topology visibility.
3. **xHCI & USB Device Mapping:**
   - Controller origin classifier matched `DEV_XXXX` without `VEN_XXXX` (e.g., `8086:777D` Arrow Lake PCH misclassified as CPU-Direct; `15B5`/`15B6` collision between Intel TB and AMD AM5).
   - `ParseHidInterfaceInstance` truncated HID instance paths at the first `#`, breaking `CM_Get_Parent` resolution.
   - No `WM_DEVICECHANGE` hotplug handling, no shared xHCI contention/bottleneck audit, no unused CPU-Direct port recommendation engine.
4. **Raw Input & Polling Rate:**
   - Missing `hDevice -> GetRawInputDeviceInfoW -> CM_Get_Parent -> xHCI` controller binding (`Source unverified`).
   - Batched `GetRawInputBuffer` packets shared `batchTick` and reset `_lastTick`, biasing delivery-interval stats at 4K–8K Hz; UI-thread sorting of 4,000 samples every 60ms.
5. **Network & Driver Awareness:**
   - Missing live CIM `MSFT_NetAdapterRssSettingData (Source=2)` readback to detect registry-vs-NDIS runtime drift.
   - Missing `*RSSProfile` enforcement warning on Windows 11 hybrid CPUs where NDIS defaults to `Balanced`.
6. **Optimization Planning & Transactional Safety:**
   - `btnApply`, `btnAutoOpt`, and `btnSecretOpt` lacked cross-device transactional rollback and pre-write stale-baseline checks.
   - Dual-CCD `Alternate Plan` duplicated `Standard` without compacting; `AutoAudit` diverged from the actual planner.
   - `Assert-ExovanceMsiRequest` rejected valid 32-message MSI; `btnApply` did not block disabling MSI on MSI-only hardware.

## 3. Target `.NET 10 x64` Modular Architecture (`DEVICE-TWEAKER-V2/src/`)

- `Exovance.Core`: Domain models, canonical `PlanDiff` (preserving `Reason`, `OperationKind`, `SnapshotId`, `GroupNumber`, `Absent` vs `Dword 0` vs `Unknown`), safety validators.
- `Exovance.Windows`: Source-generated `[LibraryImport]` P/Invoke wrappers + `SafeHandle` (`Kernel32`, `CfgMgr32`, `SetupApi`, `User32`, `Advapi32`, `UsbIoctl`).
- `Exovance.Diagnostics`:
  - `ICpuTopologyProvider` (`CpuTopologyEngine`)
  - `IUsbTopologyProvider` (`XhciUsbTopologyEngine` — deep xHCI + `EX_V2` + contention & downgrade diagnostics)
  - `IRawInputMonitor` (`RawInputWorker` — background `HWND_MESSAGE` + `GetRawInputBuffer` + xHCI binding)
  - `INetworkDriverInspector` (`NetworkDriverAwarenessEngine` — PE `.sys` NetAdapterCx detection + live CIM RSS + virtual NIC isolation)
  - `IGpuClassifier` & `ILiveIrqInspector`
- `Exovance.Optimization`: Unified `IOptimizationPlanner` (`Standard`, `Compact`, `Custom`) + consistent `AutoAuditEngine`.
- `Exovance.Recovery`: Snapshot backup/restore, stale-baseline verification, `ITransactionalApplier` (write + readback + automatic reverse rollback on failure).
- `Exovance.UI`: Native `.NET 10` WinForms (`PER_MONITOR_AWARE_V2`, `AutoScaleMode.None` + central `DeviceDpi`-keyed `DpiTheme`, custom-painted low-HWND cards, `AccessibleObject` UIA, RU/EN, 1366x768..4K, 100%–300% DPI).
- `Exovance.Tests`: xUnit synthetic test suite covering all engines, planners, rollback, DPI metrics, and resource stability (zero host writes).
