# Graph Report - Exovance-Studio  (2026-12-21)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1227 nodes · 3572 edges · 52 communities (47 shown, 5 thin omitted)
- Extraction: 93% EXTRACTED · 7% INFERRED · 0% AMBIGUOUS · INFERRED: 248 edges (avg confidence: 0.73)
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
- Community 49
- Community 51

## God Nodes (most connected - your core abstractions)
1. `Ui` - 97 edges
2. `worker_loop()` - 60 edges
3. `ExovanceGuiApp` - 59 edges
4. `RegStore` - 57 edges
5. `RegEntrySpec` - 56 edges
6. `WorkerCommand` - 52 edges
7. `Journal` - 50 edges
8. `Hive` - 45 edges
9. `apply_with_backup()` - 45 edges
10. `FullPcSnapshot` - 42 edges

## Surprising Connections (you probably didn't know these)
- `stack_hint()` --references--> `DriverStack`  [INFERRED]
  src/gui.rs → src/network.rs
- `WorkerCommand` --references--> `NetworkAdapter`  [INFERRED]
  src/gui.rs → src/network.rs
- `WorkerCommand` --references--> `ProfileResyncPlan`  [INFERRED]
  src/gui.rs → src/profile.rs
- `log_failures()` --references--> `ApplyReport`  [INFERRED]
  src/gui.rs → src/registry.rs
- `set_setting_visibility()` --references--> `ApplyReport`  [INFERRED]
  src/power_manager.rs → src/registry.rs

## Import Cycles
- 1-file cycle: `src/registry.rs -> src/registry.rs`
- 1-file cycle: `src/power_manager.rs -> src/power_manager.rs`
- 1-file cycle: `src/launchers.rs -> src/launchers.rs`
- 1-file cycle: `src/host.rs -> src/host.rs`

## Communities (52 total, 5 thin omitted)

### Community 0 - "Community 0"
Cohesion: 0.05
Nodes (86): apply_network_mode(), BINARY_SCAN_LIMIT, build_network_ops(), detect_driver_stack_from_bytes(), detect_driver_stack_from_file(), detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths(), discover_wired_adapters(), discovers_only_physical_wired_ethernet_adapters() (+78 more)

### Community 1 - "Community 1"
Cohesion: 0.08
Nodes (74): mmcss_audio_and_standard_have_separate_match_counts(), Journal, block(), compare_devices(), compare_windows(), fields(), gpu_network_and_service_arrays_match_both_menus(), menus() (+66 more)

### Community 2 - "Community 2"
Cohesion: 0.05
Nodes (45): Event, Output, PipeError, Request, malformed_protocol_and_unknown_requests_fail_closed(), only_authenticated_prefix_can_open_a_menu(), parse_line(), Bundle (+37 more)

### Community 3 - "Community 3"
Cohesion: 0.06
Nodes (47): active_audio_is_separated_and_unreadable_is_not_inactive(), adapter_id(), AUDIO, audio(), current_resolution_excludes_interlaced_and_lower_resolution_rates(), DESC, device(), displays() (+39 more)

### Community 4 - "Community 4"
Cohesion: 0.06
Nodes (50): check(), Create, Delete, desktop_reference_matches_only_selected_dwords(), Driver, DrsSetting, FreeLibrary(), Get (+42 more)

### Community 5 - "Community 5"
Cohesion: 0.06
Nodes (35): baseline_by_subgroup(), BaselineExpectation, ESPORTS_BASELINE, SET_ADAPTIVE_DISPLAY, SET_AHCI_LPM, SET_CONSOLE_LOCK_OFF, SET_CORE_PARK_MIN, SET_DISK_IDLE (+27 more)

### Community 6 - "Community 6"
Cohesion: 0.11
Nodes (40): FakePower, activate(), activate_llc_balanced(), activation_plan(), active(), args(), ARSENZA, arsenza_import_uses_its_own_guid_and_keeps_attribution() (+32 more)

### Community 7 - "Community 7"
Cohesion: 0.07
Nodes (27): ACCENT_AMBER, ACCENT_CRIMSON, ACCENT_CYAN, ACCENT_GPU, ACCENT_LAVENDER, ACCENT_PINK, ACCENT_VIOLET, BG_CANVAS (+19 more)

### Community 8 - "Community 8"
Cohesion: 0.19
Nodes (14): card_alt_frame(), card_frame(), ExovanceGuiApp, net_metric_card(), origin_badge(), pill_badge(), progress_bar(), render_audit_mini_table() (+6 more)

### Community 9 - "Community 9"
Cohesion: 0.07
Nodes (34): accent_card(), render_power_value_editor(), WorkerCommand, AcceptCurrentFingerprints, AcceptStartup, ActivatePowerProfile, ApplyGpu, ApplyMaxRefreshRate (+26 more)

### Community 10 - "Community 10"
Cohesion: 0.11
Nodes (37): active_display_device_prefixes(), all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback(), AMD_ENUM_KEY, AMD_GPU_OPTIMIZE, AMD_LEGACY_TYPO_NAME, apply_gpu_action(), build_gpu_ops(), build_gpu_ops_selected() (+29 more)

### Community 11 - "Community 11"
Cohesion: 0.06
Nodes (5): BG, MINT, MUTED, PANEL, TEXT

### Community 12 - "Community 12"
Cohesion: 0.11
Nodes (29): DisplayAdapterSummary, BackupSummaryItem, collect_backups(), collect_class_drivers(), collect_firmware_info(), collect_live_snapshot(), collect_power_state(), collect_snapshot_with_store() (+21 more)

### Community 13 - "Community 13"
Cohesion: 0.14
Nodes (18): active_scheme_label(), apply_esports_baseline(), audit_catches_15min_display_off_and_fixes_both_ac_and_dc(), audit_scheme(), audit_scheme_dyn(), AuditItem, check_active(), edit_single_setting() (+10 more)

### Community 14 - "Community 14"
Cohesion: 0.08
Nodes (12): collect_backups(), guard_target(), list_session_backups(), protected_settings_cannot_be_restored_by_a_backup(), REG_TYPE_BINARY, REG_TYPE_DWORD, REG_TYPE_EXPAND_SZ, REG_TYPE_MULTI_SZ (+4 more)

### Community 15 - "Community 15"
Cohesion: 0.13
Nodes (25): bail_read_only(), ConsoleEntry, log_failures(), LogLevel, Error, Info, Success, Warn (+17 more)

### Community 16 - "Community 16"
Cohesion: 0.11
Nodes (14): CACHE, dism_reserve_is_independent_of_servicing_activity(), Handle, Health, media_count(), parse_reserve(), read_reserve(), Reserve (+6 more)

### Community 17 - "Community 17"
Cohesion: 0.23
Nodes (12): ExovanceGuiApp, draw_ribbon(), section_header(), action(), ExovanceGuiApp, group(), heading(), matches_live() (+4 more)

### Community 18 - "Community 18"
Cohesion: 0.21
Nodes (18): accept(), BASELINE, compare(), Entry, enumerate(), fingerprint(), incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite(), MAX_BYTES (+10 more)

### Community 19 - "Community 19"
Cohesion: 0.17
Nodes (14): decode_utf16_bytes(), enumerate_guids(), from_win_guid(), read_description(), read_friendly_name(), read_hidden_flag(), read_possible_options(), read_setting_kind() (+6 more)

### Community 20 - "Community 20"
Cohesion: 0.16
Nodes (9): create_key(), Hive, Hkcu, Hklm, open_key(), OwnedHkey, root_hkey(), to_wide() (+1 more)

### Community 21 - "Community 21"
Cohesion: 0.13
Nodes (5): read_backup_snapshot(), restore_backup_file(), Backups, isolated_hkcu_backup_readback_and_restore_absent_vs_zero(), TestKey

### Community 22 - "Community 22"
Cohesion: 0.26
Nodes (8): all_legacy_sections_have_help_and_unique_routes(), catalog(), empty_menu_and_headers_are_not_actions(), Entry, Help, Request, Selection, selection_skips_headers_and_wraps()

### Community 23 - "Community 23"
Cohesion: 0.16
Nodes (14): decode_reg_value(), decode_utf16_multi_sz(), decode_utf16_sz(), encode_reg_value(), encode_utf16_multi_sz(), encode_utf16_sz(), MockKey, RegValue (+6 more)

### Community 24 - "Community 24"
Cohesion: 0.12
Nodes (16): NavTab, Dashboard, Details, Experiments, Games, GpuStudio, Hardware, Look (+8 more)

### Community 25 - "Community 25"
Cohesion: 0.17
Nodes (12): label(), BodyMode, Input, Text, compact_menu_shows_last_action_and_search_hint(), f1_view_renders_long_registry_paths_and_unicode(), frame(), matching_entries() (+4 more)

### Community 26 - "Community 26"
Cohesion: 0.14
Nodes (4): SCALES, SIZE, STEPS, viewport()

### Community 27 - "Community 27"
Cohesion: 0.22
Nodes (10): apply_with_backup_and_restore_roundtrips_created_updated_and_deleted(), inspect_ops_distinguishes_applied_drift_and_not_applied(), legacy_snapshot_remains_readable_but_incomplete_v2_is_rejected(), mock_enum_subkeys_is_case_insensitive_and_unique(), partial_failure_restores_a_zero_and_removes_new_value(), persistent_store_refuses_missing_backup_directory_before_any_io(), preflight_read_failure_aborts_entire_batch(), Dword (+2 more)

### Community 28 - "Community 28"
Cohesion: 0.21
Nodes (12): GpuAdapterDetails, audit_category(), NetworkAdapterAudit, TweakCategoryAudit, TweakOrigin, Exovance, ExovanceAndLlc, Llc (+4 more)

### Community 29 - "Community 29"
Cohesion: 0.14
Nodes (14): Mark, Audio, Bolt, Chip, Disk, Driver, Gear, Monitor (+6 more)

### Community 30 - "Community 30"
Cohesion: 0.17
Nodes (9): Phase, Capture, Closed, Focus, Press, Release, Resize, Settle (+1 more)

### Community 31 - "Community 31"
Cohesion: 0.31
Nodes (7): Invoke-AutostartFullListMenu(), Invoke-Menu(), Read-ExovanceRustReply(), Read-Host(), Send-ExovanceRustMessage(), Wait-ForEnterToContinue(), Write-StatusLine()

### Community 32 - "Community 32"
Cohesion: 0.27
Nodes (3): ExovanceGuiApp, Review, write_png()

### Community 33 - "Community 33"
Cohesion: 0.36
Nodes (10): collect_gpu_targets(), discover_all_display_adapters(), driver_versions_do_not_split_unicode_or_accept_non_numeric_suffixes(), format_nvidia_driver_version(), inspect_gpu_adapter(), read_service_enum_ids(), read_string(), read_vram_bytes() (+2 more)

### Community 34 - "Community 34"
Cohesion: 0.24
Nodes (10): run(), delete_scheme(), duplicate_scheme(), embedded_exovance_v2_pow_imports_and_matches_baseline_when_elevated(), export_scheme_pow(), extract_first_guid(), import_scheme_pow(), rename_scheme() (+2 more)

### Community 35 - "Community 35"
Cohesion: 0.29
Nodes (7): browse_subgroups_and_settings(), compare_schemes_diff(), compare_schemes_diff_highlights_differences(), format_setting_value(), load_full_scheme_tree(), PowerSettingInfo, PowerSubgroupData

### Community 36 - "Community 36"
Cohesion: 0.22
Nodes (8): GpuKeyGroup, .ALL, FlipAndDisplay, PcieAndMemory, PowerAndClockGating, PowerMizerAndPStates, RmAndAdvanced, TelemetryAndLogs

### Community 37 - "Community 37"
Cohesion: 0.33
Nodes (6): DashboardFilter, All, Changed, OnlyExovance, OnlyLlc, Unchanged

### Community 38 - "Community 38"
Cohesion: 0.33
Nodes (6): PowerProfileChoice, Arsenza, ExovanceV2, FileBalanced, FileUltimate, LlcBalanced

### Community 39 - "Community 39"
Cohesion: 0.33
Nodes (6): StatusFilter, All, Applied, Drift, NotApplied, Unavailable

### Community 41 - "Community 41"
Cohesion: 0.33
Nodes (4): answer_stays_visible_with_a_long_prompt_and_unicode(), block(), input_frame(), screen_areas()

### Community 42 - "Community 42"
Cohesion: 0.40
Nodes (3): ambience(), draw_exovance_emblem(), draw_nav_icon()

### Community 43 - "Community 43"
Cohesion: 0.40
Nodes (5): BackupEntry, BackupSnapshot, RegAction, DeleteValue, Set

### Community 44 - "Community 44"
Cohesion: 0.40
Nodes (5): RegDiffStatus, AccessDenied, Applied, Drift, NotApplied

### Community 45 - "Community 45"
Cohesion: 0.50
Nodes (4): PowerSubTab, FullSchemeManager, ProfilesAndAudit, SchemeDiff

### Community 46 - "Community 46"
Cohesion: 0.50
Nodes (4): PowerVisFilter, All, HiddenOnly, VisibleOnly

### Community 47 - "Community 47"
Cohesion: 0.50
Nodes (4): WindowsPage, Gaming, Scheduler, Security

## Knowledge Gaps
- **118 isolated node(s):** `Ndis`, `NetAdapterCx`, `Unknown`, `ModerationOff`, `ModerationOn` (+113 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 339 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **5 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Ui` connect `Community 8` to `Community 0`, `Community 1`, `Community 35`, `Community 5`, `Community 6`, `Community 7`, `Community 9`, `Community 10`, `Community 42`, `Community 11`, `Community 13`, `Community 41`, `Community 17`, `Community 49`, `Community 25`?**
  _High betweenness centrality (0.097) - this node is a cross-community bridge._
- **Are the 60 inferred relationships involving `Ui` (e.g. with `.experiments()` and `.home()`) actually correct?**
  _`Ui` has 60 INFERRED edges - model-reasoned connections that need verification._
- **What connects `Ndis`, `NetAdapterCx`, `Unknown` to the rest of the system?**
  _118 weakly-connected nodes found - possible missing edges._
- **Should `Community 0` be split into smaller, more focused modules?**
  _Cohesion score 0.050505050505050504 - nodes in this community are weakly interconnected._
- **Why does `Hive` connect `Community 20` to `Community 0`, `Community 1`, `Community 2`, `Community 3`, `Community 4`, `Community 5`, `Community 6`, `Community 7`, `Community 10`, `Community 43`, `Community 12`, `Community 14`, `Community 16`, `Community 23`, `Community 27`, `Community 28`?**
  _High betweenness centrality (0.042) - this node is a cross-community bridge._
- **Are the 3 inferred relationships involving `ExovanceGuiApp` (e.g. with `Review` and `NvidiaAudit`) actually correct?**
  _`ExovanceGuiApp` has 3 INFERRED edges - model-reasoned connections that need verification._
- **Should `Community 1` be split into smaller, more focused modules?**
  _Cohesion score 0.08244076598506979 - nodes in this community are weakly interconnected._
