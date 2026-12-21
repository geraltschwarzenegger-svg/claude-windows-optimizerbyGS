# src/profile.rs

Профиль компьютера, сверка привязки устройств, план повторного применения, совместимость схем.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/tweaks.rs (13), src/inspector.rs (11), src/network.rs (10), src/registry.rs (7), src/gpu.rs (5)

**Входящие явные связи** · src/gui.rs (13), src/diagnostics.rs (3)

**Требуют проверки** · src/registry.rs (7), src/gui.rs (1)

## Действия

- Главная · Расхождения · «Вернуть настройки» — Частично
- Главная · Сохранить профиль ПК — Studio

## Пройденные тесты этого файла

- ‘profile::tests::audio_profile_restores_only_changed_values_and_refuses_unreadable_targets’
- ‘profile::tests::detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot’
- ‘profile::tests::exact_llc_mode_is_preserved_when_power_saving_is_off’
- ‘profile::tests::legacy_profile_only_resyncs_llc_clock_and_ignores_non_llc_quantum’
- ‘profile::tests::profile_ignores_replacement_and_ambiguous_adapters’
- ‘profile::tests::profile_json_roundtrip_saves_and_loads_cleanly’
- ‘profile::tests::retired_esports_profile_cannot_change_network_settings’
- ‘profile::tests::same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once’
- ‘profile::tests::unavailable_power_scheme_never_reports_success_or_attempts_activation’
- ‘profile::tests::v1_profiles_keep_system_targets_but_never_guess_device_ids’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### profile.rs · [src/profile.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L1)

`src_profile` · группа 0


### PROFILE_SCHEMA_VERSION · [src/profile.rs:24](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L24)

`src_profile_profile_schema_version` · группа 0


### GpuProfileTarget · [src/profile.rs:27](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L27)

`src_profile_gpuprofiletarget` · группа 0

- ← references · PcProfile · src/profile.rs L55
- ← references · find_live_gpu() · src/profile.rs L196

### NicProfileTarget · [src/profile.rs:41](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L41)

`src_profile_nicprofiletarget` · группа 0

- ← references · PcProfile · src/profile.rs L55
- ← references · find_live_nic() · src/profile.rs L223

### PcProfile · [src/profile.rs:55](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L55)

`src_profile_pcprofile` · группа 0

- ← references · ExovanceGuiApp · src/gui.rs L266
- ← references · WorkerCommand · src/gui.rs L145
- ← references · WorkerEvent · src/gui.rs L247
- ← references · load_profile() · src/profile.rs L148
- → references · GpuProfileTarget · src/profile.rs L27
- → references · NicProfileTarget · src/profile.rs L41
- ← references · build_resync_plan() · src/profile.rs L377
- ← references · evaluate_drift() · src/profile.rs L373
- ← references · reconcile() · src/profile.rs L401
- ← references · refresh_profile_fingerprints() · src/profile.rs L344
- ← references · save_profile() · src/profile.rs L158
- ← references · capture_profile_from_snapshot() · src/profile.rs L250

### GpuDriftAlert · [src/profile.rs:69](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L69)

`src_profile_gpudriftalert` · группа 0

- ← references · ProfileDriftReport · src/profile.rs L96

### NicDriftAlert · [src/profile.rs:82](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L82)

`src_profile_nicdriftalert` · группа 0

- ← references · ProfileDriftReport · src/profile.rs L96

### ProfileDriftReport · [src/profile.rs:96](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L96)

`src_profile_profiledriftreport` · группа 0

- ← references · ExovanceGuiApp · src/gui.rs L266
- → references · GpuDriftAlert · src/profile.rs L69
- → references · NicDriftAlert · src/profile.rs L82
- ← references · evaluate_drift() · src/profile.rs L373
- ← references · reconcile() · src/profile.rs L401
- → method · .has_drift() · src/profile.rs L110
- → method · .needs_reapply() · src/profile.rs L127

### .has_drift() · [src/profile.rs:110](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L110)

`src_profile_profiledriftreport_has_drift` · группа 0

- ← method · ProfileDriftReport · src/profile.rs L96

### .needs_reapply() · [src/profile.rs:127](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L127)

`src_profile_profiledriftreport_needs_reapply` · группа 0

- ← method · ProfileDriftReport · src/profile.rs L96

### ProfileResyncPlan · [src/profile.rs:138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L138)

`src_profile_profileresyncplan` · группа 0

- → references · RegEntrySpec · src/registry.rs L152
- → references · Uuid · внешний символ
- ← references · build_resync_plan() · src/profile.rs L377
- ← references · reconcile() · src/profile.rs L401
- ← ?references · WorkerCommand · src/gui.rs L145

### profile_path() · [src/profile.rs:144](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L144)

`src_profile_profile_path` · группа 0

- ← calls · collect() · src/diagnostics.rs L103
- ← calls · delete_profile() · src/profile.rs L171
- ← calls · load_profile() · src/profile.rs L148
- ← calls · save_profile() · src/profile.rs L158

### load_profile() · [src/profile.rs:148](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L148)

`src_profile_load_profile` · группа 0

- ← calls · collect() · src/diagnostics.rs L103
- ← calls · worker_loop() · src/gui.rs L988
- → calls · profile_path() · src/profile.rs L144
- ← calls · profile_json_roundtrip_saves_and_loads_cleanly() · src/profile.rs L994
- → references · PcProfile · src/profile.rs L55

### save_profile() · [src/profile.rs:158](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L158)

`src_profile_save_profile` · группа 0

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · profile_json_roundtrip_saves_and_loads_cleanly() · src/profile.rs L994
- → calls · profile_path() · src/profile.rs L144
- → references · PcProfile · src/profile.rs L55

### delete_profile() · [src/profile.rs:171](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L171)

`src_profile_delete_profile` · группа 0

- ← calls · worker_loop() · src/gui.rs L988
- → calls · profile_path() · src/profile.rs L144
- ← calls · profile_json_roundtrip_saves_and_loads_cleanly() · src/profile.rs L994

### short_branch() · [src/profile.rs:180](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L180)

`src_profile_short_branch` · группа 0

- ← calls · reconcile() · src/profile.rs L401

### parse_network_mode() · [src/profile.rs:188](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L188)

`src_profile_parse_network_mode` · группа 0

- ← calls · reconcile() · src/profile.rs L401
- → references · NetworkMode · src/network.rs L47

### find_live_gpu() · [src/profile.rs:196](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L196)

`src_profile_find_live_gpu` · группа 0

- ← calls · reconcile() · src/profile.rs L401
- ← calls · refresh_profile_fingerprints() · src/profile.rs L344
- → references · GpuAdapterDetails · src/gpu.rs L776
- → references · GpuProfileTarget · src/profile.rs L27
- ← ?calls · profile_ignores_replacement_and_ambiguous_adapters() · src/profile.rs L756

### find_live_nic() · [src/profile.rs:223](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L223)

`src_profile_find_live_nic` · группа 0

- ← calls · reconcile() · src/profile.rs L401
- ← calls · refresh_profile_fingerprints() · src/profile.rs L344
- → references · NetworkAdapterAudit · src/inspector.rs L186
- → references · NicProfileTarget · src/profile.rs L41

### capture_profile_from_snapshot() · [src/profile.rs:250](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L250)

`src_profile_capture_profile_from_snapshot` · группа 0

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · audio_profile_restores_only_changed_values_and_refuses_unreadable_targets() · src/profile.rs L951
- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- ← calls · exact_llc_mode_is_preserved_when_power_saving_is_off() · src/profile.rs L861
- ← calls · profile_ignores_replacement_and_ambiguous_adapters() · src/profile.rs L756
- ← calls · retired_esports_profile_cannot_change_network_settings() · src/profile.rs L908
- ← calls · same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() · src/profile.rs L876
- ← calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- → references · FullPcSnapshot · src/inspector.rs L220
- → references · PcProfile · src/profile.rs L55

### refresh_profile_fingerprints() · [src/profile.rs:344](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L344)

`src_profile_refresh_profile_fingerprints` · группа 0

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- → calls · find_live_gpu() · src/profile.rs L196
- → calls · find_live_nic() · src/profile.rs L223
- → references · FullPcSnapshot · src/inspector.rs L220
- → references · PcProfile · src/profile.rs L55

### evaluate_drift() · [src/profile.rs:373](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L373)

`src_profile_evaluate_drift` · группа 0

- ← calls · collect() · src/diagnostics.rs L103
- ← calls · .drain_events() · src/gui.rs L843
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- → calls · reconcile() · src/profile.rs L401
- → references · FullPcSnapshot · src/inspector.rs L220
- → references · PcProfile · src/profile.rs L55
- → references · ProfileDriftReport · src/profile.rs L96
- ← ?calls · exact_llc_mode_is_preserved_when_power_saving_is_off() · src/profile.rs L861
- ← ?calls · profile_ignores_replacement_and_ambiguous_adapters() · src/profile.rs L756

### build_resync_plan() · [src/profile.rs:377](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L377)

`src_profile_build_resync_plan` · группа 0

- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · worker_loop() · src/gui.rs L988
- → calls · reconcile() · src/profile.rs L401
- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- → references · FullPcSnapshot · src/inspector.rs L220
- → references · PcProfile · src/profile.rs L55
- → references · ProfileResyncPlan · src/profile.rs L138
- ← ?calls · audio_profile_restores_only_changed_values_and_refuses_unreadable_targets() · src/profile.rs L951
- ← ?calls · exact_llc_mode_is_preserved_when_power_saving_is_off() · src/profile.rs L861
- ← ?calls · legacy_profile_only_resyncs_llc_clock_and_ignores_non_llc_quantum() · src/profile.rs L658
- ← ?calls · profile_ignores_replacement_and_ambiguous_adapters() · src/profile.rs L756
- ← ?calls · unavailable_power_scheme_never_reports_success_or_attempts_activation() · src/profile.rs L967

### pending_ops() · [src/profile.rs:383](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L383)

`src_profile_pending_ops` · группа 0

- ← calls · reconcile() · src/profile.rs L401
- → references · RegEntrySpec · src/registry.rs L152
- → references · RegEntryAudit · src/registry.rs L65

### reconcile() · [src/profile.rs:401](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L401)

`src_profile_reconcile` · группа 0

- ← calls · audio_profile_restores_only_changed_values_and_refuses_unreadable_targets() · src/profile.rs L951
- ← calls · build_resync_plan() · src/profile.rs L377
- ← calls · evaluate_drift() · src/profile.rs L373
- → calls · find_live_gpu() · src/profile.rs L196
- → calls · build_gpu_ops_selected() · src/gpu.rs L744
- → calls · short_branch() · src/profile.rs L180
- → calls · find_live_nic() · src/profile.rs L223
- → calls · parse_network_mode() · src/profile.rs L188
- → calls · build_network_ops() · src/network.rs L532
- → calls · pending_ops() · src/profile.rs L383
- → calls · win32_priority_separation_ops() · src/tweaks.rs L249
- → calls · ops_for_category() · src/profile.rs L631
- ← calls · retired_esports_profile_cannot_change_network_settings() · src/profile.rs L908
- ← calls · same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() · src/profile.rs L876
- ← calls · unavailable_power_scheme_never_reports_success_or_attempts_activation() · src/profile.rs L967
- ← calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- → references · FullPcSnapshot · src/inspector.rs L220
- → references · PcProfile · src/profile.rs L55
- → references · ProfileDriftReport · src/profile.rs L96
- → references · ProfileResyncPlan · src/profile.rs L138

### ops_for_category() · [src/profile.rs:631](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L631)

`src_profile_ops_for_category` · группа 1

- → calls · hags_enable_ops() · src/tweaks.rs L229
- → calls · fso_disable_ops() · src/tweaks.rs L126
- → calls · game_bar_disable_ops() · src/tweaks.rs L200
- → calls · game_mode_disable_ops() · src/tweaks.rs L221
- → calls · mouse_acceleration_disable_ops() · src/tweaks.rs L410
- → calls · clock_interrupts_core0_ops() · src/tweaks.rs L259
- → calls · mmcss_optimize_ops() · src/tweaks.rs L316
- → calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381
- → calls · services_safe_disable_ops() · src/tweaks.rs L273
- ← calls · reconcile() · src/profile.rs L401
- → references · RegEntrySpec · src/registry.rs L152

### legacy_profile_only_resyncs_llc_clock_and_ignores_non_llc_quantum() · [src/profile.rs:658](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L658)

`src_profile_legacy_profile_only_resyncs_llc_clock_and_ignores_non_llc_quantum` · группа 0

- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → ?calls · build_resync_plan() · src/profile.rs L377

### seed_nvidia_pc() · [src/profile.rs:673](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L673)

`src_profile_seed_nvidia_pc` · группа 0

- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- ← calls · profile_ignores_replacement_and_ambiguous_adapters() · src/profile.rs L756
- ← calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- → references · MockRegistry · src/registry.rs L1097

### profile_ignores_replacement_and_ambiguous_adapters() · [src/profile.rs:756](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L756)

`src_profile_profile_ignores_replacement_and_ambiguous_adapters` · группа 0

- → calls · seed_nvidia_pc() · src/profile.rs L673
- → calls · build_gpu_ops() · src/gpu.rs L478
- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · capture_profile_from_snapshot() · src/profile.rs L250
- → ?calls · apply_with_backup() · src/registry.rs L346
- → ?calls · find_live_gpu() · src/profile.rs L196
- → ?calls · evaluate_drift() · src/profile.rs L373
- → ?calls · build_resync_plan() · src/profile.rs L377

### detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · [src/profile.rs:778](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L778)

`src_profile_detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot` · группа 0

- → calls · seed_nvidia_pc() · src/profile.rs L673
- → calls · build_gpu_ops() · src/gpu.rs L478
- → calls · win32_priority_separation_ops() · src/tweaks.rs L249
- → calls · fso_disable_ops() · src/tweaks.rs L126
- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · capture_profile_from_snapshot() · src/profile.rs L250
- → calls · evaluate_drift() · src/profile.rs L373
- → calls · build_resync_plan() · src/profile.rs L377
- → calls · refresh_profile_fingerprints() · src/profile.rs L344
- → ?calls · apply_with_backup() · src/registry.rs L346

### wired_pc() · [src/profile.rs:840](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L840)

`src_profile_wired_pc` · группа 0

- ← calls · exact_llc_mode_is_preserved_when_power_saving_is_off() · src/profile.rs L861
- ← calls · retired_esports_profile_cannot_change_network_settings() · src/profile.rs L908
- ← calls · same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() · src/profile.rs L876
- ← calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- → references · MockRegistry · src/registry.rs L1097

### snapshot() · [src/profile.rs:856](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L856)

`src_profile_snapshot` · группа 0

- ← calls · audio_profile_restores_only_changed_values_and_refuses_unreadable_targets() · src/profile.rs L951
- ← calls · exact_llc_mode_is_preserved_when_power_saving_is_off() · src/profile.rs L861
- ← calls · retired_esports_profile_cannot_change_network_settings() · src/profile.rs L908
- ← calls · same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() · src/profile.rs L876
- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- ← calls · unavailable_power_scheme_never_reports_success_or_attempts_activation() · src/profile.rs L967
- ← calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- → references · MockRegistry · src/registry.rs L1097
- → references · FullPcSnapshot · src/inspector.rs L220

### exact_llc_mode_is_preserved_when_power_saving_is_off() · [src/profile.rs:861](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L861)

`src_profile_exact_llc_mode_is_preserved_when_power_saving_is_off` · группа 0

- → calls · wired_pc() · src/profile.rs L840
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → calls · snapshot() · src/profile.rs L856
- → calls · capture_profile_from_snapshot() · src/profile.rs L250
- → ?calls · apply_with_backup() · src/registry.rs L346
- → ?calls · evaluate_drift() · src/profile.rs L373
- → ?calls · build_resync_plan() · src/profile.rs L377

### same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() · [src/profile.rs:876](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L876)

`src_profile_same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once` · группа 0

- → calls · wired_pc() · src/profile.rs L840
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → calls · capture_profile_from_snapshot() · src/profile.rs L250
- → calls · snapshot() · src/profile.rs L856
- → calls · reconcile() · src/profile.rs L401
- → ?calls · apply_with_backup() · src/registry.rs L346

### retired_esports_profile_cannot_change_network_settings() · [src/profile.rs:908](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L908)

`src_profile_retired_esports_profile_cannot_change_network_settings` · группа 0

- → calls · wired_pc() · src/profile.rs L840
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → calls · capture_profile_from_snapshot() · src/profile.rs L250
- → calls · snapshot() · src/profile.rs L856
- → calls · reconcile() · src/profile.rs L401
- → ?calls · apply_with_backup() · src/registry.rs L346

### v1_profiles_keep_system_targets_but_never_guess_device_ids() · [src/profile.rs:921](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L921)

`src_profile_v1_profiles_keep_system_targets_but_never_guess_device_ids` · группа 0

- → calls · wired_pc() · src/profile.rs L840
- → calls · seed_nvidia_pc() · src/profile.rs L673
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → calls · build_gpu_ops() · src/gpu.rs L478
- → calls · capture_profile_from_snapshot() · src/profile.rs L250
- → calls · snapshot() · src/profile.rs L856
- → calls · reconcile() · src/profile.rs L401
- → ?calls · apply_with_backup() · src/registry.rs L346

### audio_profile_restores_only_changed_values_and_refuses_unreadable_targets() · [src/profile.rs:951](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L951)

`src_profile_audio_profile_restores_only_changed_values_and_refuses_unreadable_targets` · группа 0

- → calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381
- → calls · snapshot() · src/profile.rs L856
- → calls · capture_profile_from_snapshot() · src/profile.rs L250
- → calls · reconcile() · src/profile.rs L401
- → ?calls · apply_with_backup() · src/registry.rs L346
- → ?calls · build_resync_plan() · src/profile.rs L377

### unavailable_power_scheme_never_reports_success_or_attempts_activation() · [src/profile.rs:967](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L967)

`src_profile_unavailable_power_scheme_never_reports_success_or_attempts_activation` · группа 0

- → calls · snapshot() · src/profile.rs L856
- → calls · reconcile() · src/profile.rs L401
- → ?calls · build_resync_plan() · src/profile.rs L377

### profile_json_roundtrip_saves_and_loads_cleanly() · [src/profile.rs:994](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/profile.rs#L994)

`src_profile_profile_json_roundtrip_saves_and_loads_cleanly` · группа 0

- → calls · save_profile() · src/profile.rs L158
- → calls · load_profile() · src/profile.rs L148
- → calls · delete_profile() · src/profile.rs L171
