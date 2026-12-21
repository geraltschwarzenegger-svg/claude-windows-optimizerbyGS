# src/inspector.rs

FullPcSnapshot, проверка категорий, объединение повторяющихся целей, информация о драйверах и питании.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/registry.rs (25), src/network.rs (6), src/gpu.rs (5), src/power_manager.rs (5), src/tweaks.rs (5), src/launchers.rs (2), src/host.rs (2), src/model.rs (1), src/power.rs (1), src/equipment.rs (1), src/nvidia.rs (1), src/health.rs (1)

**Входящие явные связи** · src/gui.rs (14), src/profile.rs (11), src/diagnostics.rs (2), src/review_data.rs (1)

**Требуют проверки** · src/nvidia.rs (1), src/health.rs (1), src/equipment.rs (1), src/diagnostics.rs (1), src/review_data.rs (1), src/gui.rs (1)

## Действия

- Главная · Верх · кольцо, заголовок, «Проверить сейчас» — Частично
- Обслуживание · LLC Optimizer · проверка при входе — Частично
- Дополнительно · При первом показе и повторной активации — Частично

## Пройденные тесты этого файла

- ‘inspector::tests::collects_full_pc_and_registry_state_from_mock_store’
- ‘inspector::tests::dashboard_counts_shared_keys_once_and_uses_llc’
- ‘inspector::tests::mmcss_audio_and_standard_have_separate_match_counts’
- ‘inspector::tests::wired_preview_keeps_separate_network_targets’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### inspector.rs · [src/inspector.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L1)

`src_inspector` · группа 12


### TweakOrigin · [src/inspector.rs:21](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L21)

`src_inspector_tweakorigin` · группа 28

- ← references · TweakCategoryAudit · src/inspector.rs L145
- ← references · .matches_dash_filter() · src/gui.rs L3435
- ← references · .render_matrix_row() · src/gui.rs L3451
- ← references · origin_badge() · src/gui.rs L6640
- ← references · audit_category() · src/inspector.rs L456
- → case_of · Exovance · src/inspector.rs L22
- → case_of · Llc · src/inspector.rs L23
- → case_of · ExovanceAndLlc · src/inspector.rs L24
- → method · .label() · src/inspector.rs L28

### Exovance · [src/inspector.rs:22](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L22)

`src_inspector_tweakorigin_exovance` · группа 28

- ← case_of · TweakOrigin · src/inspector.rs L21

### Llc · [src/inspector.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L23)

`src_inspector_tweakorigin_llc` · группа 28

- ← case_of · TweakOrigin · src/inspector.rs L21

### ExovanceAndLlc · [src/inspector.rs:24](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L24)

`src_inspector_tweakorigin_exovanceandllc` · группа 28

- ← case_of · TweakOrigin · src/inspector.rs L21

### .label() · [src/inspector.rs:28](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L28)

`src_inspector_tweakorigin_label` · группа 28

- ← method · TweakOrigin · src/inspector.rs L21

### CpuInfo · [src/inspector.rs:38](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L38)

`src_inspector_cpuinfo` · группа 12

- ← references · FullPcSnapshot · src/inspector.rs L220
- → method · .topology_label() · src/inspector.rs L51

### .topology_label() · [src/inspector.rs:51](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L51)

`src_inspector_cpuinfo_topology_label` · группа 12

- ← method · CpuInfo · src/inspector.rs L38

### OsInfo · [src/inspector.rs:66](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L66)

`src_inspector_osinfo` · группа 12

- ← references · FullPcSnapshot · src/inspector.rs L220
- → method · .full_build_string() · src/inspector.rs L77

### .full_build_string() · [src/inspector.rs:77](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L77)

`src_inspector_osinfo_full_build_string` · группа 12

- ← method · OsInfo · src/inspector.rs L66

### FirmwareInfo · [src/inspector.rs:86](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L86)

`src_inspector_firmwareinfo` · группа 12

- ← references · FullPcSnapshot · src/inspector.rs L220
- ← references · collect_firmware_info() · src/inspector.rs L572
- → method · .motherboard_label() · src/inspector.rs L97

### .motherboard_label() · [src/inspector.rs:97](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L97)

`src_inspector_firmwareinfo_motherboard_label` · группа 12

- ← method · FirmwareInfo · src/inspector.rs L86

### SystemDriverEntry · [src/inspector.rs:120](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L120)

`src_inspector_systemdriverentry` · группа 12

- ← references · SubsystemDrivers · src/inspector.rs L131
- ← references · collect_class_drivers() · src/inspector.rs L590
- ← ?references · render_driver_column() · src/gui.rs L6220

### SubsystemDrivers · [src/inspector.rs:131](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L131)

`src_inspector_subsystemdrivers` · группа 12

- → references · SystemDriverEntry · src/inspector.rs L120
- ← references · FullPcSnapshot · src/inspector.rs L220
- ← references · collect_subsystem_drivers() · src/inspector.rs L655

### RamInfo · [src/inspector.rs:138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L138)

`src_inspector_raminfo` · группа 12

- ← references · read_ram_info() · src/inspector.rs L315
- ← references · FullPcSnapshot · src/inspector.rs L220

### TweakCategoryAudit · [src/inspector.rs:145](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L145)

`src_inspector_tweakcategoryaudit` · группа 28

- → references · TweakOrigin · src/inspector.rs L21
- → references · AuditSummary · src/registry.rs L77
- ← references · FullPcSnapshot · src/inspector.rs L220
- ← references · .category() · src/inspector.rs L248
- → references · RegEntryAudit · src/registry.rs L65
- ← references · audit_category() · src/inspector.rs L456

### ServiceStateRow · [src/inspector.rs:157](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L157)

`src_inspector_servicestaterow` · группа 12

- ← references · FullPcSnapshot · src/inspector.rs L220
- → method · .start_mode_label() · src/inspector.rs L165

### .start_mode_label() · [src/inspector.rs:165](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L165)

`src_inspector_servicestaterow_start_mode_label` · группа 12

- ← method · ServiceStateRow · src/inspector.rs L157

### NetworkAdapterAudit · [src/inspector.rs:186](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L186)

`src_inspector_networkadapteraudit` · группа 28

- → references · RegEntryAudit · src/registry.rs L65
- → references · AuditSummary · src/registry.rs L77
- → references · NetworkAdapter · src/network.rs L70
- ← references · FullPcSnapshot · src/inspector.rs L220
- ← references · find_live_nic() · src/profile.rs L223

### PowerLiveState · [src/inspector.rs:198](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L198)

`src_inspector_powerlivestate` · группа 12

- ← references · FullPcSnapshot · src/inspector.rs L220
- → references · Uuid · внешний символ
- → references · SchemeSummary · src/power_manager.rs L46
- → references · AuditItem · src/power_manager.rs L231
- ← references · collect_power_state() · src/inspector.rs L480

### BackupSummaryItem · [src/inspector.rs:212](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L212)

`src_inspector_backupsummaryitem` · группа 12

- ← references · collect_backups() · src/inspector.rs L544
- ← references · FullPcSnapshot · src/inspector.rs L220

### FullPcSnapshot · [src/inspector.rs:220](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L220)

`src_inspector_fullpcsnapshot` · группа 12

- → references · RegEntryAudit · src/registry.rs L65
- → references · CpuInfo · src/inspector.rs L38
- → references · FirmwareInfo · src/inspector.rs L86
- → references · OsInfo · src/inspector.rs L66
- → references · SubsystemDrivers · src/inspector.rs L131
- → references · PowerLiveState · src/inspector.rs L198
- ← references · ExovanceGuiApp · src/gui.rs L266
- ← references · WorkerEvent · src/gui.rs L247
- → references · RamInfo · src/inspector.rs L138
- → references · DisplaySnapshot · src/launchers.rs L320
- → references · DisplayAdapterSummary · src/gpu.rs L792
- → references · GpuAdapterDetails · src/gpu.rs L776
- → references · TweakCategoryAudit · src/inspector.rs L145
- → references · ServiceStateRow · src/inspector.rs L157
- → references · NetworkAdapterAudit · src/inspector.rs L186
- → references · BackupSummaryItem · src/inspector.rs L212
- ← references · .render_clock_and_audio() · src/gui.rs L4204
- ← references · .render_power_diff_tab() · src/gui.rs L4735
- ← references · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← references · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← references · .render_subsystems_card() · src/gui.rs L3332
- ← references · .render_tweak_card() · src/gui.rs L4356
- ← references · .select_gpu() · src/gui.rs L3487
- ← references · build_resync_plan() · src/profile.rs L377
- ← references · capture_profile_from_snapshot() · src/profile.rs L250
- ← references · evaluate_drift() · src/profile.rs L373
- ← references · reconcile() · src/profile.rs L401
- ← references · refresh_profile_fingerprints() · src/profile.rs L344
- ← references · collect_live_snapshot() · src/inspector.rs L565
- ← references · collect_snapshot_with_store() · src/inspector.rs L694
- ← references · snapshot() · src/profile.rs L856
- → method · .category() · src/inspector.rs L248
- → method · .registry_overview() · src/inspector.rs L253
- → method · .total_registry_audited() · src/inspector.rs L287
- → ?references · NvidiaAudit · src/nvidia.rs L16
- → ?references · Health · src/health.rs L6
- → ?references · Equipment · src/equipment.rs L6
- ← ?references · add_audit() · src/diagnostics.rs L154
- ← ?references · snapshot() · src/review_data.rs L3

### .category() · [src/inspector.rs:248](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L248)

`src_inspector_fullpcsnapshot_category` · группа 28

- → references · TweakCategoryAudit · src/inspector.rs L145
- ← method · FullPcSnapshot · src/inspector.rs L220

### .registry_overview() · [src/inspector.rs:253](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L253)

`src_inspector_fullpcsnapshot_registry_overview` · группа 12

- ← calls · dashboard_counts_shared_keys_once_and_uses_llc() · src/inspector.rs L1062
- ← calls · .total_registry_audited() · src/inspector.rs L287
- → references · AuditSummary · src/registry.rs L77
- ← method · FullPcSnapshot · src/inspector.rs L220

### .total_registry_audited() · [src/inspector.rs:287](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L287)

`src_inspector_fullpcsnapshot_total_registry_audited` · группа 12

- → calls · .registry_overview() · src/inspector.rs L253
- ← method · FullPcSnapshot · src/inspector.rs L220

### read_str() · [src/inspector.rs:293](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L293)

`src_inspector_read_str` · группа 12

- ← calls · collect_class_drivers() · src/inspector.rs L590
- ← calls · collect_firmware_info() · src/inspector.rs L572
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · Hive · src/registry.rs L10
- → references · RegStore · src/registry.rs L206

### read_dword() · [src/inspector.rs:307](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L307)

`src_inspector_read_dword` · группа 12

- ← calls · collect_firmware_info() · src/inspector.rs L572
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · Hive · src/registry.rs L10
- → references · RegStore · src/registry.rs L206

### read_ram_info() · [src/inspector.rs:315](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L315)

`src_inspector_read_ram_info` · группа 12

- → references · RamInfo · src/inspector.rs L138
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694

### read_cpu_core_topology() · [src/inspector.rs:337](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L337)

`src_inspector_read_cpu_core_topology` · группа 12

- ← calls · collect_snapshot_with_store() · src/inspector.rs L694

### decode_win32_priority_separation() · [src/inspector.rs:399](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L399)

`src_inspector_decode_win32_priority_separation` · группа 12

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← ?calls · collects_full_pc_and_registry_state_from_mock_store() · src/inspector.rs L1117

### audit_category() · [src/inspector.rs:456](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L456)

`src_inspector_audit_category` · группа 28

- → calls · inspect_ops() · src/registry.rs L86
- → calls · summarize_audit() · src/registry.rs L129
- → references · RegEntrySpec · src/registry.rs L152
- → references · TweakOrigin · src/inspector.rs L21
- → references · RegStore · src/registry.rs L206
- → references · TweakCategoryAudit · src/inspector.rs L145
- ← ?calls · collect_snapshot_with_store() · src/inspector.rs L694

### collect_power_state() · [src/inspector.rs:480](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L480)

`src_inspector_collect_power_state` · группа 12

- → calls · read_hiberboot_status() · src/power.rs L200
- → calls · audit_scheme_dyn() · src/power_manager.rs L328
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · PowerBackend · src/power_manager.rs L243
- → references · RegStore · src/registry.rs L206
- → references · PowerLiveState · src/inspector.rs L198

### collect_backups() · [src/inspector.rs:544](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L544)

`src_inspector_collect_backups` · группа 12

- → calls · list_session_backups() · src/registry.rs L646
- → calls · read_backup_snapshot() · src/registry.rs L522
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · BackupSummaryItem · src/inspector.rs L212

### collect_live_snapshot() · [src/inspector.rs:565](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L565)

`src_inspector_collect_live_snapshot` · группа 12

- ← calls · collect() · src/diagnostics.rs L103
- ← calls · worker_loop() · src/gui.rs L988
- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · FullPcSnapshot · src/inspector.rs L220

### collect_firmware_info() · [src/inspector.rs:572](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L572)

`src_inspector_collect_firmware_info` · группа 12

- → calls · read_str() · src/inspector.rs L293
- → calls · read_dword() · src/inspector.rs L307
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · RegStore · src/registry.rs L206
- → references · FirmwareInfo · src/inspector.rs L86

### collect_class_drivers() · [src/inspector.rs:590](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L590)

`src_inspector_collect_class_drivers` · группа 12

- → calls · read_str() · src/inspector.rs L293
- → calls · clean() · src/model.rs L73
- ← calls · collect_subsystem_drivers() · src/inspector.rs L655
- → references · SystemDriverEntry · src/inspector.rs L120
- → references · RegStore · src/registry.rs L206

### collect_subsystem_drivers() · [src/inspector.rs:655](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L655)

`src_inspector_collect_subsystem_drivers` · группа 12

- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · collect_class_drivers() · src/inspector.rs L590
- → references · RegStore · src/registry.rs L206
- → references · SubsystemDrivers · src/inspector.rs L131

### collect_snapshot_with_store() · [src/inspector.rs:694](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L694)

`src_inspector_collect_snapshot_with_store` · группа 12

- ← calls · audit_counts_agree_with_overview_and_missing_data_is_not_success() · src/diagnostics.rs L472
- ← calls · collect_live_snapshot() · src/inspector.rs L565
- → calls · scan() · src/equipment.rs L37
- → calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381
- → calls · read_cpu_core_topology() · src/inspector.rs L337
- → calls · read_str() · src/inspector.rs L293
- → calls · read_dword() · src/inspector.rs L307
- → calls · collect_firmware_info() · src/inspector.rs L572
- → calls · windows_x64() · src/host.rs L34
- → calls · is_admin() · src/host.rs L79
- → calls · read_ram_info() · src/inspector.rs L315
- → calls · list_active_displays() · src/launchers.rs L330
- → calls · discover_all_display_adapters() · src/gpu.rs L908
- → calls · discover_gpu_targets() · src/gpu.rs L428
- → calls · inspect_gpu_adapter() · src/gpu.rs L857
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → calls · inspect_ops() · src/registry.rs L86
- → calls · summarize_audit() · src/registry.rs L129
- → calls · moderation_state_with_store() · src/network.rs L457
- → calls · collect_subsystem_drivers() · src/inspector.rs L655
- → calls · collect_power_state() · src/inspector.rs L480
- → calls · collect_backups() · src/inspector.rs L544
- → calls · scan() · src/nvidia.rs L126
- → calls · mpo_disable_ops() · src/tweaks.rs L107
- → calls · scan() · src/health.rs L21
- ← calls · collects_full_pc_and_registry_state_from_mock_store() · src/inspector.rs L1117
- ← calls · dashboard_counts_shared_keys_once_and_uses_llc() · src/inspector.rs L1062
- ← calls · mmcss_audio_and_standard_have_separate_match_counts() · src/inspector.rs L1090
- ← calls · wired_preview_keeps_separate_network_targets() · src/inspector.rs L1036
- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- ← calls · legacy_profile_only_resyncs_llc_clock_and_ignores_non_llc_quantum() · src/profile.rs L658
- ← calls · profile_ignores_replacement_and_ambiguous_adapters() · src/profile.rs L756
- ← calls · snapshot() · src/profile.rs L856
- ← calls · snapshot() · src/review_data.rs L3
- → references · PowerBackend · src/power_manager.rs L243
- → references · RegStore · src/registry.rs L206
- → references · FullPcSnapshot · src/inspector.rs L220
- → ?calls · audit_category() · src/inspector.rs L456

### wired_preview_keeps_separate_network_targets() · [src/inspector.rs:1036](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L1036)

`src_inspector_wired_preview_keeps_separate_network_targets` · группа 12

- → calls · collect_snapshot_with_store() · src/inspector.rs L694

### dashboard_counts_shared_keys_once_and_uses_llc() · [src/inspector.rs:1062](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L1062)

`src_inspector_dashboard_counts_shared_keys_once_and_uses_llc` · группа 12

- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · .registry_overview() · src/inspector.rs L253
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → calls · apply_with_backup() · src/registry.rs L346

### mmcss_audio_and_standard_have_separate_match_counts() · [src/inspector.rs:1090](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L1090)

`src_inspector_mmcss_audio_and_standard_have_separate_match_counts` · группа 1

- → calls · apply_with_backup() · src/registry.rs L346
- → calls · mmcss_optimize_ops() · src/tweaks.rs L316
- → calls · mmcss_enable_ops() · src/tweaks.rs L296
- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381

### collects_full_pc_and_registry_state_from_mock_store() · [src/inspector.rs:1117](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L1117)

`src_inspector_collects_full_pc_and_registry_state_from_mock_store` · группа 12

- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → ?calls · decode_win32_priority_separation() · src/inspector.rs L399
