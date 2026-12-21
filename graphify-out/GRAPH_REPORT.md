# Graph Report - Exovance  (2026-12-21)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 5357 nodes · 15628 edges · 144 communities (128 shown, 16 thin omitted)
- Extraction: 90% EXTRACTED · 10% INFERRED · 0% AMBIGUOUS · INFERRED: 1530 edges (avg confidence: 0.83)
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
- Community 51
- Community 52
- Community 53
- Community 54
- Community 55
- Community 56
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
- Community 70
- Community 71
- Community 72
- Community 73
- Community 74
- Community 75
- Community 76
- Community 77
- Community 78
- Community 79
- Community 80
- Community 81
- Community 82
- Community 83
- Community 84
- Community 85
- Community 86
- Community 87
- Community 88
- Community 89
- Community 90
- Community 91
- Community 92
- Community 93
- Community 94
- Community 95
- Community 96
- Community 97
- Community 98
- Community 99
- Community 100
- Community 101
- Community 102
- Community 103
- Community 104
- Community 105
- Community 106
- Community 107
- Community 108
- Community 109
- Community 110
- Community 111
- Community 112
- Community 113
- Community 114
- Community 115
- Community 116
- Community 117
- Community 118
- Community 119
- Community 120
- Community 121
- Community 123
- Community 124
- Community 125
- Community 126
- Community 127
- Community 128
- Community 129
- Community 130
- Community 131
- Community 132
- Community 133
- Community 136
- Community 142
- Community 143

## God Nodes (most connected - your core abstractions)
1. `DpiTheme` - 121 edges
2. `MainForm` - 108 edges
3. `Ui` - 97 edges
4. `StateValue` - 68 edges
5. `Exovance.Core` - 67 edges
6. `ExovanceGuiApp` - 59 edges
7. `Test-DeviceTweakerRWEnNVMeDisabled()` - 59 edges
8. `Test-DeviceTweakerRWEnNVMeDisabled()` - 59 edges
9. `SettingTarget` - 58 edges
10. `RegStore` - 57 edges

## Surprising Connections (you probably didn't know these)
- `session()` --references--> `version`  [INFERRED]
  Exovance-Studio/src/nvidia.rs → .github/workflows/release-rust.yml
- `Get-CachedProcessor()` --calls--> `Get-CimInstance()`  [INFERRED]
  DEVICE-TWEAKER-V2/Exovance-DeviceTweaker-v2.ps1 → tests/Test-GpuRegistry.ps1
- `Update-ConfigFile()` --calls--> `Test-Path()`  [INFERRED]
  DEVICE-TWEAKER-V2/Exovance-DeviceTweaker-v2.ps1 → tests/Test-GpuRegistry.ps1
- `Write-ConfigFileEntriesLocal()` --calls--> `Test-Path()`  [INFERRED]
  DEVICE-TWEAKER-V2/Exovance-DeviceTweaker-v2.ps1 → tests/Test-GpuRegistry.ps1
- `Get-CachedProcessor()` --calls--> `Get-CimInstance()`  [INFERRED]
  DEVICE-TWEAKER/DEVICE-TWEAKER-UPDATE-2026-LLG-X-LLC-UPDATED.ps1 → tests/Test-GpuRegistry.ps1

## Import Cycles
- 1-file cycle: `EXOVANCE-RUST/src/launchers.rs -> EXOVANCE-RUST/src/launchers.rs`
- 1-file cycle: `EXOVANCE-RUST/src/registry.rs -> EXOVANCE-RUST/src/registry.rs`
- 1-file cycle: `Exovance-Studio/src/launchers.rs -> Exovance-Studio/src/launchers.rs`
- 1-file cycle: `Exovance-Studio/src/power_manager.rs -> Exovance-Studio/src/power_manager.rs`
- 1-file cycle: `Exovance-Studio/src/registry.rs -> Exovance-Studio/src/registry.rs`
- 1-file cycle: `Exovance-Studio/src/host.rs -> Exovance-Studio/src/host.rs`
- 1-file cycle: `EXOVANCE-RUST/src/host.rs -> EXOVANCE-RUST/src/host.rs`

## Communities (144 total, 16 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.02
Nodes (134): Add-DeviceTweakerFunctionTiming(), Add-DeviceTweakerMergedTypesFromSource(), Add-DeviceTweakerUniquePathText(), Add-SecretReason(), Add-SmtSetOverlays(), Apply-AsyncHydrationResultsToUI(), Compare-DeviceTweakerEndpointEntry(), Compare-DeviceTweakerGpuPair() (+126 more)

### Community 1 - "Community 1"
Cohesion: 0.02
Nodes (102): Add-DeviceTweakerFunctionTiming(), Add-DeviceTweakerMergedTypesFromSource(), Compare-DeviceTweakerEndpointEntry(), Compare-DeviceTweakerGpuPair(), ConvertFrom-PciLtrLatencyNs(), ConvertTo-DeviceTweakerAffinityUInt64(), ConvertTo-DeviceTweakerAudioEndpointFormFactorValue(), ConvertTo-DeviceTweakerAudioEndpointInfoList() (+94 more)

### Community 2 - "Community 2"
Cohesion: 0.04
Nodes (61): StateValue, BinaryValue, DwordValue, Kind, QwordValue, StringValue, UnknownReason, ExecutionPlan (+53 more)

### Community 3 - "Community 3"
Cohesion: 0.05
Nodes (104): Add-ExovanceWriteFailure(), Assert-ExovanceAffinityMask(), Assert-ExovanceBackup(), Assert-ExovanceHost(), Assert-ExovanceMsiRequest(), Assert-ExovanceProcessorGroups(), Assert-ExovanceRssProfile(), Assert-ExovanceRssSnapshot() (+96 more)

### Community 4 - "Community 4"
Cohesion: 0.05
Nodes (103): Add-DeviceTweakerHdaFlatResult(), Add-DeviceTweakerPciAerDpcAcsFlatResult(), Add-DeviceTweakerPciAspmFlatResult(), Add-DeviceTweakerPciL1ssFlatResult(), Add-DeviceTweakerPciLinkFlatResult(), Add-DeviceTweakerPciLtrObffFlatResult(), Add-DeviceTweakerPciRebarFlatResult(), Apply-AsyncHdaRintcntResultsToUI() (+95 more)

### Community 5 - "Community 5"
Cohesion: 0.04
Nodes (103): Assert-PciKnownInterruptRawDwordWriteBounds(), Assert-PciPhysicalLayerRawWriteBounds(), ConvertFrom-PciLtrLatencyNs(), ConvertFrom-PciPhysicalLayerCapabilitySelector(), ConvertTo-PciFeatureMaskNames(), ConvertTo-PciFlitExtendedCapabilityName(), ConvertTo-PciLaneListText(), ConvertTo-PciLaneMarginCommandTypeName() (+95 more)

### Community 6 - "Community 6"
Cohesion: 0.04
Nodes (100): Assert-PciKnownInterruptRawDwordWriteBounds(), Assert-PciPhysicalLayerRawWriteBounds(), ConvertFrom-PciPhysicalLayerCapabilitySelector(), ConvertTo-PciFeatureMaskNames(), ConvertTo-PciFlitExtendedCapabilityName(), ConvertTo-PciLaneListText(), ConvertTo-PciLaneMarginCommandTypeName(), ConvertTo-PciLaneMarginReceiverName() (+92 more)

### Community 7 - "Community 7"
Cohesion: 0.05
Nodes (100): Add-DeviceTweakerHdaFlatResult(), Add-DeviceTweakerPciAerDpcAcsFlatResult(), Add-DeviceTweakerPciAspmFlatResult(), Add-DeviceTweakerPciL1ssFlatResult(), Add-DeviceTweakerPciLinkFlatResult(), Add-DeviceTweakerPciLtrObffFlatResult(), Add-DeviceTweakerPciRebarFlatResult(), Apply-AsyncHdaRintcntResultsToUI() (+92 more)

### Community 8 - "Community 8"
Cohesion: 0.05
Nodes (28): CpuInterruptSlice, CpuInterruptSummary, DriverInterruptDetail, InterruptAccumulator, CpuCounter, CpuSliceCounter, DriverCounter, MutableSecondBucket (+20 more)

### Community 9 - "Community 9"
Cohesion: 0.05
Nodes (49): CpuTopologySnapshot, Group0Cpus, PreferredGamingCcd, ReservedCpuSetSnapshot, EffectiveLiveAllocated, EffectiveLiveParked, EffectiveLiveRealTime, EffectiveOutOfRangeBits (+41 more)

### Community 10 - "Community 10"
Cohesion: 0.05
Nodes (93): Apply-AsyncNVMeInterruptCoalescingResultsToUI(), ConvertTo-NVMeArbitrationObject(), ConvertTo-NVMeErrorRecoveryObject(), ConvertTo-NVMeHostControlledThermalManagementObject(), ConvertTo-NVMeNumberOfQueuesObject(), Expand-DeviceTweakerResultItems(), Format-DeviceTweakerErrorRecordForUi(), Format-NVMeApstPowerReadbackLabel() (+85 more)

### Community 11 - "Community 11"
Cohesion: 0.06
Nodes (90): Journal, apply_highest_refresh_rate(), highest_refresh_rate_requires_windows_on_non_windows(), run_apps_menu(), run_device_tweaker_submenu(), run_nvpi_submenu(), spawn_exe(), run_network_menu() (+82 more)

### Community 12 - "Community 12"
Cohesion: 0.07
Nodes (81): gpu_entries(), mmcss_audio_and_standard_have_separate_match_counts(), Journal, block(), compare_devices(), compare_windows(), fields(), gpu_network_and_service_arrays_match_both_menus() (+73 more)

### Community 13 - "Community 13"
Cohesion: 0.05
Nodes (54): active_scheme_label(), apply_esports_baseline(), audit_catches_15min_display_off_and_fixes_both_ac_and_dc(), audit_scheme(), AuditItem, baseline_by_subgroup(), BaselineExpectation, browse_subgroups_and_settings() (+46 more)

### Community 14 - "Community 14"
Cohesion: 0.05
Nodes (48): RawInputDeviceTelemetry, RawInputSnapshot, UsbConnectionStatus, DeviceCausedOvercurrent, DeviceConnected, DeviceEnumerating, DeviceFailedEnumeration, DeviceGeneralFailure (+40 more)

### Community 15 - "Community 15"
Cohesion: 0.04
Nodes (79): Add-DeviceTweakerFormattedLogEntry(), Add-DeviceTweakerGpuPciMatchesFromDisplayClassCodeFallback(), Add-DeviceTweakerGpuPciMatchesFromLookup(), Add-DeviceTweakerNativeDiscoveryLogs(), Add-DeviceTweakerPciLookupRecord(), Add-UsbEndpointRoleSpecToken(), Append-DeviceTweakerFormattedLogEntry(), Build-UsbControllerMaxSpeedLabelLookup() (+71 more)

### Community 16 - "Community 16"
Cohesion: 0.05
Nodes (42): embedded_bundle_is_complete_and_never_replaces_files(), FILES, resources!, unpack(), collect(), collect_gpu_targets(), collect_kernel_tweaks(), collect_with_store() (+34 more)

### Community 17 - "Community 17"
Cohesion: 0.04
Nodes (78): Add-DeviceTweakerFormattedLogEntry(), Add-DeviceTweakerGpuPciMatchesFromDisplayClassCodeFallback(), Add-DeviceTweakerGpuPciMatchesFromLookup(), Add-DeviceTweakerNativeDiscoveryLogs(), Add-DeviceTweakerPciLookupRecord(), Add-UsbEndpointRoleSpecToken(), Append-DeviceTweakerFormattedLogEntry(), Build-UsbControllerMaxSpeedLabelLookup() (+70 more)

### Community 18 - "Community 18"
Cohesion: 0.05
Nodes (77): Apply-AsyncNVMeInterruptCoalescingResultsToUI(), ConvertTo-NVMeArbitrationObject(), ConvertTo-NVMeErrorRecoveryObject(), ConvertTo-NVMeHostControlledThermalManagementObject(), Expand-DeviceTweakerResultItems(), Format-DeviceTweakerErrorRecordForUi(), Format-NVMeApstPowerReadbackLabel(), Format-NVMeArbitrationReadbackLabel() (+69 more)

### Community 19 - "Community 19"
Cohesion: 0.05
Nodes (35): DeviceDriverDetails, HasPackageSysVersionMismatch, DriverSignatureStatus, FileMissing, InvalidOrUntrusted, NotSigned, PnpReportedSigned, Unavailable (+27 more)

### Community 20 - "Community 20"
Cohesion: 0.03
Nodes (64): PaletteTests, DpiTheme, AccentFill, AccentFillHover, AccentOnPrimaryText, AccentPrimary, AccentPrimaryDim, AccentSecondary (+56 more)

### Community 21 - "Community 21"
Cohesion: 0.08
Nodes (6): MainForm, SelectedProfile, CanEditReservation, HasPendingReservation, SelectedCoreMapMode, Program

### Community 22 - "Community 22"
Cohesion: 0.05
Nodes (33): BackupEntry, BackupSnapshot, collect_backups(), encode_reg_value(), encode_utf16_multi_sz(), encode_utf16_sz(), list_session_backups(), REG_TYPE_BINARY (+25 more)

### Community 23 - "Community 23"
Cohesion: 0.05
Nodes (26): CpuSetState, Allocated, AllocatedToTargetProcess, None, Parked, RealTime, LogicalCpuInfo, IsAllocated (+18 more)

### Community 24 - "Community 24"
Cohesion: 0.06
Nodes (61): Add-DeviceTweakerDirectoryCandidate(), Add-DeviceTweakerUniquePathText(), Add-DeviceUiBuildRegistryPathForSnapshot(), Apply-IRQCountsForUI(), Backup-DeviceSettings(), Calculate-IRQCountsForUI(), Clear-DeviceAffinity(), Close-DeviceUiBuildRegistryKeys() (+53 more)

### Community 25 - "Community 25"
Cohesion: 0.12
Nodes (14): NetworkAdapterSnapshot, PciDeviceSnapshot, RssState, PciLocationInfo, ManualDeviceEdit, ManualPlanBuildResult, ManualRssEdit, CoreMap2AndRecoveryV003Tests (+6 more)

### Community 26 - "Community 26"
Cohesion: 0.07
Nodes (35): apply_with_backup_and_restore_roundtrips_created_updated_and_deleted(), create_key(), decode_reg_value(), decode_utf16_multi_sz(), decode_utf16_sz(), guard_target(), Hive, Hkcu (+27 more)

### Community 27 - "Community 27"
Cohesion: 0.08
Nodes (42): discover_all_display_adapters(), DisplayAdapterSummary, GpuAdapterDetails, inspect_gpu_adapter(), read_service_enum_ids(), read_string(), read_vram_bytes(), audit_category() (+34 more)

### Community 28 - "Community 28"
Cohesion: 0.05
Nodes (16): ExovanceDarkListView, ColumnCollection, ColumnDef, Text, Width, Columns, HeaderHeight, ItemCollection (+8 more)

### Community 29 - "Community 29"
Cohesion: 0.07
Nodes (55): Add-PciMpsPathNode(), ConvertFrom-PciL1ssPowerOnUs(), ConvertFrom-PciL1ssThresholdNs(), ConvertFrom-PciPacketSizeBytes(), ConvertTo-PciAspmModeName(), ConvertTo-PciAspmSupportedNames(), ConvertTo-PciExpressPortTypeName(), ConvertTo-PciL1ssMaskName() (+47 more)

### Community 30 - "Community 30"
Cohesion: 0.07
Nodes (55): Add-PciMpsPathNode(), ConvertFrom-PciL1ssPowerOnUs(), ConvertFrom-PciL1ssThresholdNs(), ConvertFrom-PciPacketSizeBytes(), ConvertTo-PciAspmModeName(), ConvertTo-PciAspmSupportedNames(), ConvertTo-PciExpressPortTypeName(), ConvertTo-PciL1ssMaskName() (+47 more)

### Community 31 - "Community 31"
Cohesion: 0.07
Nodes (48): dashboard_counts_shared_keys_once_and_uses_llc(), apply_network_mode(), BINARY_SCAN_LIMIT, build_network_ops(), detect_driver_stack_from_bytes(), detect_driver_stack_from_file(), detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths(), discover_wired_adapters() (+40 more)

### Community 32 - "Community 32"
Cohesion: 0.10
Nodes (3): CoreMapCellSummary, HasAnyWarning, CoreMapControl

### Community 33 - "Community 33"
Cohesion: 0.07
Nodes (12): BG, MINT, MUTED, PANEL, ScreenGuard, TEXT, BG, MINT (+4 more)

### Community 34 - "Community 34"
Cohesion: 0.14
Nodes (7): IReservedCpuSetsProvider, ReservedCpuSetDecodeResult, ReservedCpuSetPlan, ReservedCpuSetsCodec, ReservedCpuSetValidationResult, ReservedCpuSetsProvider, ReservedCpuSetsTests

### Community 35 - "Community 35"
Cohesion: 0.07
Nodes (32): ACCENT_AMBER, accent_card(), ACCENT_CRIMSON, ACCENT_CYAN, ACCENT_GPU, ACCENT_LAVENDER, ACCENT_PINK, ACCENT_VIOLET (+24 more)

### Community 36 - "Community 36"
Cohesion: 0.09
Nodes (41): active_display_device_prefixes(), AMD_ENUM_KEY, AMD_GPU_OPTIMIZE, AMD_LEGACY_TYPO_NAME, apply_gpu_action(), build_gpu_ops(), CLASS_PREFIX, collect_targets_from_ids() (+33 more)

### Community 37 - "Community 37"
Cohesion: 0.09
Nodes (47): baseline_by_subgroup(), BaselineExpectation, delete_scheme(), duplicate_scheme(), enumerate_guids(), ESPORTS_BASELINE, export_scheme_pow(), extract_first_guid() (+39 more)

### Community 38 - "Community 38"
Cohesion: 0.07
Nodes (49): Clear-RWEInteractiveInstances(), Build-PollingRateLookup(), Clear-RWEInteractiveInstances(), Convert-RWEverythingOutputToUInt64(), ConvertTo-HdaMmioHexAddress(), ConvertTo-RWECompactText(), Format-HdaRingSizeLabel(), Format-HdaRintcntLabel() (+41 more)

### Community 39 - "Community 39"
Cohesion: 0.11
Nodes (40): FakePower, activate(), activate_llc_balanced(), activation_plan(), active(), args(), ARSENZA, arsenza_import_uses_its_own_guid_and_keeps_attribution() (+32 more)

### Community 40 - "Community 40"
Cohesion: 0.08
Nodes (45): active_display_device_prefixes(), all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback(), AMD_ENUM_KEY, AMD_GPU_OPTIMIZE, AMD_LEGACY_TYPO_NAME, apply_gpu_action(), build_gpu_ops(), build_gpu_ops_selected() (+37 more)

### Community 41 - "Community 41"
Cohesion: 0.05
Nodes (40): DeviceCategory, Audio, Gpu, Network, Other, Storage, UsbXhci, GpuClass (+32 more)

### Community 42 - "Community 42"
Cohesion: 0.10
Nodes (7): NativeSetupApi, SpDeviceInterfaceData, NativeUserAndDpiApi, NativeMsg, RawInputDevice, RawInputHeader, RawMouse

### Community 43 - "Community 43"
Cohesion: 0.06
Nodes (38): PowerProfileChoice, Arsenza, ExovanceV2, FileBalanced, FileUltimate, LlcBalanced, render_power_value_editor(), WorkerCommand (+30 more)

### Community 44 - "Community 44"
Cohesion: 0.08
Nodes (40): apply_esports_netsh(), apply_network_mode(), BINARY_SCAN_LIMIT, build_network_ops(), detect_driver_stack_from_bytes(), detect_driver_stack_from_file(), detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths(), discover_wired_adapters() (+32 more)

### Community 45 - "Community 45"
Cohesion: 0.08
Nodes (24): create_key(), decode_reg_value(), decode_utf16_multi_sz(), decode_utf16_sz(), Hive, Hkcu, Hklm, MockKey (+16 more)

### Community 46 - "Community 46"
Cohesion: 0.14
Nodes (37): audio_profile_restores_only_changed_values_and_refuses_unreadable_targets(), build_resync_plan(), capture_profile_from_snapshot(), delete_profile(), detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot(), evaluate_drift(), exact_llc_mode_is_preserved_when_power_saving_is_off(), find_live_gpu() (+29 more)

### Community 47 - "Community 47"
Cohesion: 0.08
Nodes (41): Apply-AsyncHydrationResultsToUI(), Build-PollingRateLookup(), Convert-RWEverythingOutputToUInt64(), ConvertTo-RWECompactText(), Enable-HardwareAcceleratedGpuScheduling(), Get-AsyncIMODHydrationWorkerScript(), Get-CachedUSBControllers(), Get-DeviceTweakerDriverBlockDiagnostics() (+33 more)

### Community 48 - "Community 48"
Cohesion: 0.11
Nodes (25): highest_refresh_rate_requires_windows_on_non_windows(), active_scheme_label(), apply_esports_baseline(), audit_catches_15min_display_off_and_fixes_both_ac_and_dc(), audit_scheme(), audit_scheme_dyn(), AuditItem, browse_subgroups_and_settings() (+17 more)

### Community 49 - "Community 49"
Cohesion: 0.19
Nodes (11): card_alt_frame(), card_frame(), ExovanceGuiApp, net_metric_card(), pill_badge(), render_audit_mini_table(), render_diff_badge(), render_driver_column() (+3 more)

### Community 50 - "Community 50"
Cohesion: 0.09
Nodes (8): LiveIrqAllocation, Evidence, LiveIrqResourceParser, PeImportInspector, RawInputDeviceBinder, WindowsHardwareSystemScanner, DeviceScanRegressionTests, RawInputAndNetworkDriverTests

### Community 51 - "Community 51"
Cohesion: 0.08
Nodes (27): check(), Create, Delete, desktop_reference_matches_only_selected_dwords(), Driver, DrsSetting, FreeLibrary(), Get (+19 more)

### Community 52 - "Community 52"
Cohesion: 0.11
Nodes (28): check(), Bundle, data_root(), decode(), is_admin(), output_text(), powershell(), quote_win_arg() (+20 more)

### Community 53 - "Community 53"
Cohesion: 0.12
Nodes (13): CcdDomainInfo, CpuVendor, Amd, Intel, Unknown, ICpuTopologyProvider, CppcRatingRecord, CpuTopologyBuilder (+5 more)

### Community 54 - "Community 54"
Cohesion: 0.14
Nodes (30): FakePower, activate(), activate_llc_balanced(), activation_plan(), active(), args(), ARSENZA, arsenza_import_uses_its_own_guid_and_keeps_attribution() (+22 more)

### Community 55 - "Community 55"
Cohesion: 0.13
Nodes (36): Add-SecretReason(), Add-SmtSetOverlays(), Assign-AudioPCIDevice(), Assign-AudioPCIDeviceSecret(), Assign-GPUDevice(), Assign-GPUDeviceSecret(), Assign-NICDevice(), Assign-NICDeviceSecret() (+28 more)

### Community 56 - "Community 56"
Cohesion: 0.07
Nodes (8): DesktopRegressionTests, ExovanceDropdown, DarkPopupListBox, CommittedIndex, FormatItem, Items, SelectedIndex, SelectedItem

### Community 57 - "Community 57"
Cohesion: 0.06
Nodes (35): run, if, needs, permissions, runs-on, steps, GH_TOKEN, jobs (+27 more)

### Community 58 - "Community 58"
Cohesion: 0.08
Nodes (11): ExovanceButton, ChipAccent, IsActiveChip, Variant, ExovanceButtonVariant, FilterChip, PrimaryAccent, Secondary (+3 more)

### Community 59 - "Community 59"
Cohesion: 0.12
Nodes (34): Add-DeviceUiBuildRegistryPathForSnapshot(), Assign-AudioPCIDevice(), Assign-AudioPCIDeviceSecret(), Assign-NICDevice(), Assign-NICDeviceSecret(), Assign-USBDevice(), Assign-USBDeviceSecret(), AutoLog() (+26 more)

### Community 60 - "Community 60"
Cohesion: 0.14
Nodes (3): NativeCfgMgrAndUsbApi, DevPropKey, PresentDevice

### Community 61 - "Community 61"
Cohesion: 0.11
Nodes (11): IUsbTopologyProvider, UsbNegotiatedSpeed, FullSpeed12Mbps, HighSpeed480Mbps, LowSpeed, SuperSpeed5Gbps, SuperSpeedPlus10Gbps, SuperSpeedPlus20Gbps (+3 more)

### Community 63 - "Community 63"
Cohesion: 0.21
Nodes (15): ExovanceGuiApp, ambience(), draw_exovance_emblem(), draw_ribbon(), section_header(), action(), ExovanceGuiApp, group() (+7 more)

### Community 64 - "Community 64"
Cohesion: 0.06
Nodes (31): run, jobs, rust, os, name, on, pull_request, push (+23 more)

### Community 65 - "Community 65"
Cohesion: 0.06
Nodes (31): concurrency, cancel-in-progress, group, run, WGPU_BACKEND, jobs, verify, name (+23 more)

### Community 66 - "Community 66"
Cohesion: 0.18
Nodes (3): GpuClassifier, RedactedDiagnosticsExporter, XhciInstanceIdParser

### Community 67 - "Community 67"
Cohesion: 0.11
Nodes (25): bail_read_only(), ConsoleEntry, log_color(), log_failures(), LogLevel, Error, Info, Success (+17 more)

### Community 68 - "Community 68"
Cohesion: 0.11
Nodes (7): DemoWindow, Program, SampleGrid, GridMetrics, Height, Rows, Width

### Community 69 - "Community 69"
Cohesion: 0.13
Nodes (8): disp_change_codes_map_cleanly(), format_disp_change_code(), attached_displays(), disp_change_codes_map_cleanly(), format_disp_change_code(), from_wide_z(), resolve_kit_app(), resolves_kit_apps_from_resources_or_fallback()

### Community 70 - "Community 70"
Cohesion: 0.11
Nodes (15): CACHE, dism_reserve_is_independent_of_servicing_activity(), Handle, Health, media_count(), parse_reserve(), read_reserve(), Reserve (+7 more)

### Community 71 - "Community 71"
Cohesion: 0.12
Nodes (12): Backend, Event, Output, PipeError, Request, malformed_protocol_and_unknown_requests_fail_closed(), only_authenticated_prefix_can_open_a_menu(), parse_line() (+4 more)

### Community 73 - "Community 73"
Cohesion: 0.11
Nodes (15): UsbDeviceRole, Audio, AudioDuplex, Bluetooth, Camera, GameController, GamingDongle, Hub (+7 more)

### Community 74 - "Community 74"
Cohesion: 0.20
Nodes (22): NvidiaAudit, apply_v5(), Backup, between(), CACHE, Change, diff(), execute() (+14 more)

### Community 75 - "Community 75"
Cohesion: 0.16
Nodes (21): active_audio_is_separated_and_unreadable_is_not_inactive(), adapter_id(), AUDIO, audio(), current_resolution_excludes_interlaced_and_lower_resolution_rates(), DESC, device(), displays() (+13 more)

### Community 76 - "Community 76"
Cohesion: 0.11
Nodes (16): PollingRateTier, Hz1000, Hz125, Hz2000, Hz250, Hz4000, Hz500, Hz8000 (+8 more)

### Community 77 - "Community 77"
Cohesion: 0.11
Nodes (12): ExovanceGuiApp, Phase, Capture, Closed, Focus, Press, Release, Resize (+4 more)

### Community 78 - "Community 78"
Cohesion: 0.16
Nodes (14): decode_utf16_bytes(), enumerate_guids(), from_win_guid(), read_description(), read_friendly_name(), read_possible_options(), read_setting_kind(), read_wide_string() (+6 more)

### Community 79 - "Community 79"
Cohesion: 0.21
Nodes (5): NativeDriverSignatureApi, CatalogInfo, WinTrustCatalogInfo, WinTrustData, WinTrustFileInfo

### Community 80 - "Community 80"
Cohesion: 0.19
Nodes (4): RssCapabilities, ReservedCpuSetsGuard, SafetyValidators, ValidationResult

### Community 81 - "Community 81"
Cohesion: 0.10
Nodes (16): clean(), device_text_cannot_inject_terminal_escape_sequences(), answer_stays_visible_with_a_long_prompt_and_unicode(), block(), BodyMode, Busy, Input, Text (+8 more)

### Community 82 - "Community 82"
Cohesion: 0.09
Nodes (22): concurrency, cancel-in-progress, group, GH_REPO, GH_TOKEN, RELEASE_SHA, RELEASE_VERSION, jobs (+14 more)

### Community 83 - "Community 83"
Cohesion: 0.11
Nodes (13): IRawInputMonitor, IsRunning, RawInputMonitorWorker, IsRunning, TrackedDevice, BoundXhciInstanceId, BoundXhciName, DevicePath (+5 more)

### Community 84 - "Community 84"
Cohesion: 0.10
Nodes (7): Exovance.UI, CppcEventParser, ManualEditPlanBuilder, ResetToDefaultsPlanner, RestoreGuard, AppIcon, Instance

### Community 85 - "Community 85"
Cohesion: 0.27
Nodes (5): Exovance.Diagnostics.Cpu, Exovance.Recovery, Exovance.Optimization, Exovance.Tests, WinFormsGuiCollectionDefinition

### Community 86 - "Community 86"
Cohesion: 0.16
Nodes (22): Get-Device-Addresses(), ConvertTo-DeviceTweakerPlainDeviceText(), Find-DeviceTweakerPciIdsResolvedParts(), Get-CachedDeviceTweakerPciIdsIndex(), Get-Device-Addresses(), Get-DeviceTweakerDistinctIdentifierPrefix(), Get-DeviceTweakerFirstNonWhiteSpaceToken(), Get-DeviceTweakerPciIdentity() (+14 more)

### Community 87 - "Community 87"
Cohesion: 0.19
Nodes (10): all_legacy_sections_have_help_and_unique_routes(), catalog(), empty_menu_and_headers_are_not_actions(), Entry, Help, label(), Selection, selection_skips_headers_and_wraps() (+2 more)

### Community 88 - "Community 88"
Cohesion: 0.13
Nodes (10): CoreMapAccessibleObject, CoreTileAccessibleObject, Bounds, Name, Role, CpuCellAccessibleObject, Bounds, Name (+2 more)

### Community 89 - "Community 89"
Cohesion: 0.19
Nodes (18): apply_display(), apply_highest_refresh_rate(), best_at_current_settings(), build_target_devmode(), DisplayMode, DisplaySnapshot, enumerate_modes(), list_active_displays() (+10 more)

### Community 90 - "Community 90"
Cohesion: 0.26
Nodes (18): accept(), BASELINE, compare(), Entry, enumerate(), fingerprint(), incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite(), MAX_BYTES (+10 more)

### Community 91 - "Community 91"
Cohesion: 0.19
Nodes (16): Bundle, add_audit(), audit_counts_agree_with_overview_and_missing_data_is_not_success(), collect(), collect_gpu_targets(), collect_kernel_tweaks(), collect_with_store(), collects_kernel_tweaks_and_gpu_targets_from_store() (+8 more)

### Community 92 - "Community 92"
Cohesion: 0.11
Nodes (20): jobs, linux, windows, name, runs-on, steps, name, on (+12 more)

### Community 93 - "Community 93"
Cohesion: 0.21
Nodes (11): all_legacy_sections_have_help_and_unique_routes(), catalog(), clean(), device_text_cannot_inject_terminal_escape_sequences(), empty_menu_and_headers_are_not_actions(), Entry, Help, label() (+3 more)

### Community 94 - "Community 94"
Cohesion: 0.13
Nodes (14): answer_stays_visible_with_a_long_prompt_and_unicode(), block(), BodyMode, Input, Text, compact_menu_shows_last_action_and_search_hint(), f1_view_renders_long_registry_paths_and_unicode(), frame() (+6 more)

### Community 95 - "Community 95"
Cohesion: 0.25
Nodes (16): Exovance.Core, Exovance.Diagnostics, Exovance.Optimization, Exovance.Recovery, Exovance.Tests, Exovance.UI, Microsoft.NET.Sdk, Exovance.Windows (+8 more)

### Community 96 - "Community 96"
Cohesion: 0.20
Nodes (11): decode_utf16_bytes(), read_description(), read_friendly_name(), read_possible_options(), read_setting_kind(), read_wide_string(), SettingKind, Options (+3 more)

### Community 97 - "Community 97"
Cohesion: 0.13
Nodes (7): Assert-Throws(), Assert-True(), Get-PnpDevice(), Invoke-Menu(), Apply-AnsiFrame(), Assert-FrameBounds(), Assert-True()

### Community 98 - "Community 98"
Cohesion: 0.20
Nodes (4): Exovance.Diagnostics.Irq, Exovance.Diagnostics.Network, Exovance.Diagnostics.RawInput, Exovance.Diagnostics

### Community 99 - "Community 99"
Cohesion: 0.19
Nodes (9): Difference, Field, Intent, PlanDiff, Reading, Absent, Present, Unknown (+1 more)

### Community 100 - "Community 100"
Cohesion: 0.23
Nodes (18): Apply-ExovanceDeviceFilter(), Build-ExovanceDeviceToolbar(), Get-DeviceSelectionCoresForDualCCD(), Get-ExovanceAutoAuditReport(), Get-ExovanceCpuProfileSummary(), Get-ExovancePlatformSnapshot(), Get-ExovanceSettingsPath(), Get-ExovanceUiLanguage() (+10 more)

### Community 101 - "Community 101"
Cohesion: 0.21
Nodes (5): UiLanguage, En, Ru, UiStrings, XhciVisualCardControl

### Community 102 - "Community 102"
Cohesion: 0.12
Nodes (14): Symbol, Audio, Brand, Cpu, Devices, Gpu, Mouse, Network (+6 more)

### Community 103 - "Community 103"
Cohesion: 0.19
Nodes (4): NativeUsbHotplugWatcher, CmNotifyCallback, CmNotifyFilterDeviceInterface, IsActive

### Community 104 - "Community 104"
Cohesion: 0.24
Nodes (16): ConvertTo-HdaMmioHexAddress(), Format-HdaRingSizeLabel(), Format-HdaRintcntLabel(), Format-HdaSupportedRingSizesText(), Get-HdaRingSizeBytes(), Get-HdaRintcnt(), Get-HdaRintcntEffectiveResponses(), Get-HdaSupportedRingSizeValues() (+8 more)

### Community 106 - "Community 106"
Cohesion: 0.27
Nodes (5): PnpUsbDeviceMetadata, RawUsbHubProbe, RawUsbPortProbe, XhciDeepDiagnosticsTests, DevNodeDescendantInfo

### Community 107 - "Community 107"
Cohesion: 0.12
Nodes (16): NavTab, Dashboard, Details, Experiments, Games, GpuStudio, Hardware, Look (+8 more)

### Community 108 - "Community 108"
Cohesion: 0.22
Nodes (4): Exovance.Core, Exovance.Diagnostics.Xhci, XhciOriginClassification, XhciOriginClassifier

### Community 109 - "Community 109"
Cohesion: 0.28
Nodes (15): ConvertTo-DeviceTweakerPlainDeviceText(), Find-DeviceTweakerPciIdsResolvedParts(), Get-CachedDeviceTweakerPciIdsIndex(), Get-DeviceTweakerDistinctIdentifierPrefix(), Get-DeviceTweakerFirstNonWhiteSpaceToken(), Get-DeviceTweakerPciIdentity(), Get-DeviceTweakerPciIdsPath(), Get-DeviceTweakerPciIdsPathFast() (+7 more)

### Community 110 - "Community 110"
Cohesion: 0.23
Nodes (9): CoreTier, EfficiencyLowPower, EfficiencyRing, Homogeneous, Performance, CpuAffinityGridLayoutEngine, CpuCellLayout, CpuGridLayoutResult (+1 more)

### Community 111 - "Community 111"
Cohesion: 0.26
Nodes (12): apply_all(), attached_displays(), build_target_devmode(), DisplayMode, enumerate_modes(), from_wide_z(), mode_from_devmode(), read_current_mode() (+4 more)

### Community 112 - "Community 112"
Cohesion: 0.17
Nodes (15): steps, id, name, run, shell, uses, with, working-directory (+7 more)

### Community 113 - "Community 113"
Cohesion: 0.14
Nodes (14): Mark, Audio, Bolt, Chip, Disk, Driver, Gear, Monitor (+6 more)

### Community 114 - "Community 114"
Cohesion: 0.23
Nodes (3): ChangeHistory, ChangeRecord, PendingRestart

### Community 115 - "Community 115"
Cohesion: 0.29
Nodes (12): ConvertTo-NVMeNumberOfQueuesObject(), Format-NVMeNumberOfQueuesReadbackLabel(), Format-NVMeNumberOfQueuesUnsupportedLabel(), Get-AsyncNVMeNumberOfQueuesApplyWorkerScript(), Get-NVMeNumberOfQueues(), New-NVMeNumberOfQueuesUnsupportedObject(), Set-NVMeNumberOfQueues(), Set-NVMeNumberOfQueuesControlsFromState() (+4 more)

### Community 116 - "Community 116"
Cohesion: 0.31
Nodes (7): Invoke-AutostartFullListMenu(), Invoke-Menu(), Read-ExovanceRustReply(), Read-Host(), Send-ExovanceRustMessage(), Wait-ForEnterToContinue(), Write-StatusLine()

### Community 117 - "Community 117"
Cohesion: 0.31
Nodes (7): Invoke-AutostartFullListMenu(), Invoke-Menu(), Read-ExovanceRustReply(), Read-Host(), Send-ExovanceRustMessage(), Wait-ForEnterToContinue(), Write-StatusLine()

### Community 118 - "Community 118"
Cohesion: 0.27
Nodes (9): Event, Output, PipeError, Request, malformed_protocol_and_unknown_requests_fail_closed(), only_authenticated_prefix_can_open_a_menu(), parse_line(), Reply (+1 more)

### Community 120 - "Community 120"
Cohesion: 0.25
Nodes (8): run, windows, version, working-directory, defaults, name, outputs, runs-on

### Community 121 - "Community 121"
Cohesion: 0.36
Nodes (5): Assert-Throws(), Assert-True(), Get-Payload(), Test-NvpiFixture(), Test-ResourceFixture()

### Community 123 - "Community 123"
Cohesion: 0.29
Nodes (7): ApplyStatus, BlockedByUnknownState, NoChangesNeeded, RollbackPartialFailure, RolledBackAfterFailure, StaleBaselineConflict, Succeeded

### Community 124 - "Community 124"
Cohesion: 0.33
Nodes (5): origin_badge(), TweakOrigin, Exovance, ExovanceAndLlc, Llc

### Community 125 - "Community 125"
Cohesion: 0.33
Nodes (6): NetworkDriverModel, LegacyNdis, Ndis6, NetAdapterCx, Unknown, Virtual

### Community 126 - "Community 126"
Cohesion: 0.33
Nodes (5): RssEditMode, Disabled, EnabledCustom, KeepCurrent, RssPlanBuilder

### Community 127 - "Community 127"
Cohesion: 0.33
Nodes (6): DashboardFilter, All, Changed, OnlyExovance, OnlyLlc, Unchanged

### Community 128 - "Community 128"
Cohesion: 0.33
Nodes (6): StatusFilter, All, Applied, Drift, NotApplied, Unavailable

### Community 130 - "Community 130"
Cohesion: 0.40
Nodes (5): RegDiffStatus, AccessDenied, Applied, Drift, NotApplied

### Community 131 - "Community 131"
Cohesion: 0.50
Nodes (4): PowerSubTab, FullSchemeManager, ProfilesAndAudit, SchemeDiff

### Community 132 - "Community 132"
Cohesion: 0.50
Nodes (4): PowerVisFilter, All, HiddenOnly, VisibleOnly

### Community 133 - "Community 133"
Cohesion: 0.50
Nodes (4): WindowsPage, Gaming, Scheduler, Security

## Knowledge Gaps
- **497 isolated node(s):** `En`, `Ru`, `Audio`, `Brand`, `Cpu` (+492 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 1041 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **16 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `MainForm` connect `Community 21` to `Community 2`, `Community 8`, `Community 9`, `Community 14`, `Community 20`, `Community 23`, `Community 25`, `Community 28`, `Community 32`, `Community 41`, `Community 50`, `Community 56`, `Community 58`, `Community 62`, `Community 68`, `Community 83`, `Community 98`, `Community 101`, `Community 103`, `Community 105`, `Community 114`?**
  _High betweenness centrality (0.098) - this node is a cross-community bridge._
- **Are the 23 inferred relationships involving `DpiTheme` (e.g. with `CoreMap2AndRecoveryV003Tests.CoreMap2_AllEightModesRenderCleanlyAcrossDpiScalesAndResolutions()` and `CoreMap2AndRecoveryV003Tests.DiagnosticsWindow_AndRestartPrompt_ConstructScaleAndDefaultSafely()`) actually correct?**
  _`DpiTheme` has 23 INFERRED edges - model-reasoned connections that need verification._
- **What connects `En`, `Ru`, `Audio` to the rest of the system?**
  _497 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.01719672640629856 - nodes in this community are weakly interconnected._
- **Why does `CoreMapControl` connect `Community 32` to `Community 56`, `Community 101`, `Community 9`, `Community 105`, `Community 50`, `Community 84`, `Community 20`, `Community 21`, `Community 88`, `Community 25`, `Community 58`?**
  _High betweenness centrality (0.033) - this node is a cross-community bridge._
- **Are the 5 inferred relationships involving `MainForm` (e.g. with `DesktopRegressionTests.EmptySearchKeepsAValidFontAfterPaletteChanges()` and `DesktopRegressionTests.Refresh_PreservesStagedReservationUntilDiscarded()`) actually correct?**
  _`MainForm` has 5 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.01869295363271267 - nodes in this community are weakly interconnected._
