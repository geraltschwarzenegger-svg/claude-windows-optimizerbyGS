# src/registry.rs

RegStore, WindowsRegistry, JSON-копии, проверка до и после записи, контроль конфликтов и частичного отказа.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Входящие явные связи** · src/tweaks.rs (36), src/inspector.rs (25), src/gpu.rs (15), src/gui.rs (14), src/network.rs (9), src/profile.rs (7), src/power_manager.rs (6), src/diagnostics.rs (5), src/equipment.rs (5), src/power.rs (1)

**Требуют проверки** · src/gpu.rs (8), src/profile.rs (7), src/network.rs (4), src/win_sandbox.rs (4), src/power_manager.rs (2), src/studio_pages.rs (2), src/gui.rs (1), src/diagnostics.rs (1), src/host.rs (1), src/nvidia.rs (1)

## Действия

- Главная · Расхождения · «Вернуть настройки» — Частично
- Главная · Восстановление JSON — Studio
- Железо · GPU Studio — Studio
- Железо · Сеть — Studio
- Игры · Game Bar · тумблер — Частично
- Игры · Выключить MPO · тумблер — Частично
- Игры · Выключить модерацию прерываний · тумблер — Реализовано
- Windows · Печать — Частично
- Windows · Поиск по файлам — Частично
- Windows · Microsoft Defender и * дополнительная карточка «Открыть» — Только просмотр
- Windows · Целостность памяти (VBS) — Только просмотр
- Windows · Брандмауэр Windows — Только просмотр
- Windows · Проверка CFG в программах — Только просмотр
- Windows · Защиты процессов — Только просмотр
- Эксперименты · MMCSS · приоритеты звука и сети, тумблер — Частично
- Эксперименты · «Звук заикается» перед тумблером — Частично

## Пройденные тесты этого файла

- ‘registry::tests::apply_with_backup_and_restore_roundtrips_created_updated_and_deleted’
- ‘registry::tests::inspect_ops_distinguishes_applied_drift_and_not_applied’
- ‘registry::tests::legacy_snapshot_remains_readable_but_incomplete_v2_is_rejected’
- ‘registry::tests::mock_enum_subkeys_is_case_insensitive_and_unique’
- ‘registry::tests::partial_failure_restores_a_zero_and_removes_new_value’
- ‘registry::tests::persistent_store_refuses_missing_backup_directory_before_any_io’
- ‘registry::tests::preflight_read_failure_aborts_entire_batch’
- ‘registry::tests::protected_settings_cannot_be_restored_by_a_backup’
- ‘registry::tests::restore_protects_later_edits_and_is_idempotent’
- ‘registry::tests::utf16_roundtrip_for_sz_and_multi_sz’
- ‘registry::tests::write_without_create_key_fails_when_missing’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### registry.rs · [src/registry.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1)

`src_registry` · группа 14


### Hive · [src/registry.rs:10](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L10)

`src_registry_hive` · группа 20

- ← references · .delete_value() · src/registry.rs L1035
- ← references · .key_exists() · src/registry.rs L883
- ← references · .enum_subkeys() · src/registry.rs L887
- ← references · .read_value() · src/registry.rs L928
- ← references · .write_value() · src/registry.rs L998
- ← references · BackupEntry · src/registry.rs L259
- ← references · RegEntryAudit · src/registry.rs L65
- ← references · RegEntrySpec · src/registry.rs L152
- ← references · MockRegistry · src/registry.rs L1097
- ← references · read_dword() · src/inspector.rs L307
- ← references · read_str() · src/inspector.rs L293
- ← references · create_key() · src/registry.rs L854
- ← references · .delete_value() · src/registry.rs L1196
- ← references · .enum_subkeys() · src/registry.rs L1140
- ← references · .key_exists() · src/registry.rs L1135
- ← references · .read_value() · src/registry.rs L1162
- ← references · .seed() · src/registry.rs L1123
- ← references · .seed_key() · src/registry.rs L1108
- ← references · .write_value() · src/registry.rs L1174
- ← references · open_key() · src/registry.rs L828
- ← references · .delete() · src/registry.rs L196
- ← references · .dword() · src/registry.rs L160
- ← references · .sz() · src/registry.rs L178
- ← references · .delete_value() · src/registry.rs L220
- ← references · .enum_subkeys() · src/registry.rs L210
- ← references · .key_exists() · src/registry.rs L209
- ← references · .read_value() · src/registry.rs L211
- ← references · .write_value() · src/registry.rs L212
- ← references · root_hkey() · src/registry.rs L817
- → case_of · Hklm · src/registry.rs L11
- → case_of · Hkcu · src/registry.rs L12
- → method · .as_prefix() · src/registry.rs L16

### Hklm · [src/registry.rs:11](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L11)

`src_registry_hive_hklm` · группа 20

- ← case_of · Hive · src/registry.rs L10

### Hkcu · [src/registry.rs:12](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L12)

`src_registry_hive_hkcu` · группа 20

- ← case_of · Hive · src/registry.rs L10

### .as_prefix() · [src/registry.rs:16](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L16)

`src_registry_hive_as_prefix` · группа 20

- ← method · Hive · src/registry.rs L10

### RegValue · [src/registry.rs:26](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L26)

`src_registry_regvalue` · группа 23

- ← references · RegEntryAudit · src/registry.rs L65
- ← references · .read_value() · src/registry.rs L928
- ← references · .write_value() · src/registry.rs L998
- ← references · RegAction · src/registry.rs L146
- ← references · BackupEntry · src/registry.rs L259
- ← references · decode_reg_value() · src/registry.rs L762
- ← references · MockKey · src/registry.rs L1090
- ← references · .read_value() · src/registry.rs L1162
- ← references · .read_value() · src/registry.rs L211
- ← references · encode_reg_value() · src/registry.rs L750
- ← references · .seed() · src/registry.rs L1123
- ← references · .write_value() · src/registry.rs L1174
- ← references · .write_value() · src/registry.rs L212
- → case_of · Dword · src/registry.rs L27
- → case_of · Qword · src/registry.rs L28
- → case_of · String · src/registry.rs L29
- → case_of · ExpandString · src/registry.rs L30
- → case_of · MultiString · src/registry.rs L31
- → case_of · Binary · src/registry.rs L32
- → method · .display_short() · src/registry.rs L37

### Dword · [src/registry.rs:27](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L27)

`src_registry_regvalue_dword` · группа 27

- ← references · apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() · src/registry.rs L1317
- ← references · decode_reg_value() · src/registry.rs L762
- ← references · inspect_ops_distinguishes_applied_drift_and_not_applied() · src/registry.rs L1430
- ← references · partial_failure_restores_a_zero_and_removes_new_value() · src/registry.rs L1245
- ← references · .dword() · src/registry.rs L160
- ← references · restore_protects_later_edits_and_is_idempotent() · src/registry.rs L1296
- ← case_of · RegValue · src/registry.rs L26
- ← ?references · isolated_hkcu_backup_readback_and_restore_absent_vs_zero() · src/win_sandbox.rs L64

### Qword · [src/registry.rs:28](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L28)

`src_registry_regvalue_qword` · группа 23

- ← references · decode_reg_value() · src/registry.rs L762
- ← case_of · RegValue · src/registry.rs L26

### String · [src/registry.rs:29](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L29)

`src_registry_regvalue_string` · группа 23

- ← case_of · RegValue · src/registry.rs L26

### ExpandString · [src/registry.rs:30](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L30)

`src_registry_regvalue_expandstring` · группа 23

- ← references · decode_reg_value() · src/registry.rs L762
- ← case_of · RegValue · src/registry.rs L26

### MultiString · [src/registry.rs:31](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L31)

`src_registry_regvalue_multistring` · группа 23

- ← references · decode_reg_value() · src/registry.rs L762
- ← references · utf16_roundtrip_for_sz_and_multi_sz() · src/registry.rs L1210
- ← case_of · RegValue · src/registry.rs L26

### Binary · [src/registry.rs:32](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L32)

`src_registry_regvalue_binary` · группа 23

- ← references · decode_reg_value() · src/registry.rs L762
- ← case_of · RegValue · src/registry.rs L26

### .display_short() · [src/registry.rs:37](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L37)

`src_registry_regvalue_display_short` · группа 23

- ← method · RegValue · src/registry.rs L26

### RegDiffStatus · [src/registry.rs:56](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L56)

`src_registry_regdiffstatus` · группа 44

- ← references · RegEntryAudit · src/registry.rs L65
- ← references · render_diff_badge() · src/gui.rs L6689
- → case_of · Applied · src/registry.rs L57
- → case_of · NotApplied · src/registry.rs L58
- → case_of · Drift · src/registry.rs L59
- → case_of · AccessDenied · src/registry.rs L60

### Applied · [src/registry.rs:57](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L57)

`src_registry_regdiffstatus_applied` · группа 44

- ← case_of · RegDiffStatus · src/registry.rs L56

### NotApplied · [src/registry.rs:58](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L58)

`src_registry_regdiffstatus_notapplied` · группа 44

- ← case_of · RegDiffStatus · src/registry.rs L56

### Drift · [src/registry.rs:59](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L59)

`src_registry_regdiffstatus_drift` · группа 44

- ← case_of · RegDiffStatus · src/registry.rs L56

### AccessDenied · [src/registry.rs:60](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L60)

`src_registry_regdiffstatus_accessdenied` · группа 44

- ← case_of · RegDiffStatus · src/registry.rs L56

### RegEntryAudit · [src/registry.rs:65](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L65)

`src_registry_regentryaudit` · группа 28

- ← references · NetworkAdapterAudit · src/inspector.rs L186
- ← references · FullPcSnapshot · src/inspector.rs L220
- → references · RegValue · src/registry.rs L26
- → references · Hive · src/registry.rs L10
- → references · RegDiffStatus · src/registry.rs L56
- ← references · TweakCategoryAudit · src/inspector.rs L145
- ← references · inspect_ops() · src/registry.rs L86
- ← references · .registry_rows() · src/gui.rs L4197
- ← references · .render_gpu_table() · src/gui.rs L3846
- ← references · render_audit_mini_table() · src/gui.rs L6706
- ← references · pending_ops() · src/profile.rs L383
- ← references · summarize_audit() · src/registry.rs L129
- ← ?references · GpuAdapterDetails · src/gpu.rs L776
- ← ?references · module_audit() · src/diagnostics.rs L133
- ← ?references · matches_live() · src/studio_pages.rs L971

### AuditSummary · [src/registry.rs:77](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L77)

`src_registry_auditsummary` · группа 28

- ← references · NetworkAdapterAudit · src/inspector.rs L186
- ← references · TweakCategoryAudit · src/inspector.rs L145
- ← references · .registry_overview() · src/inspector.rs L253
- ← references · summarize_audit() · src/registry.rs L129
- ← ?references · GpuAdapterDetails · src/gpu.rs L776

### inspect_ops() · [src/registry.rs:86](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L86)

`src_registry_inspect_ops` · группа 28

- ← calls · inspect_gpu_adapter() · src/gpu.rs L857
- ← calls · audit_category() · src/inspector.rs L456
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · .read_value() · src/registry.rs L1162
- ← calls · inspect_ops_distinguishes_applied_drift_and_not_applied() · src/registry.rs L1430
- → references · RegEntryAudit · src/registry.rs L65
- → references · RegEntrySpec · src/registry.rs L152
- → references · RegStore · src/registry.rs L206

### summarize_audit() · [src/registry.rs:129](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L129)

`src_registry_summarize_audit` · группа 28

- ← calls · module_audit() · src/diagnostics.rs L133
- ← calls · inspect_gpu_adapter() · src/gpu.rs L857
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · audit_category() · src/inspector.rs L456
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- ← calls · inspect_ops_distinguishes_applied_drift_and_not_applied() · src/registry.rs L1430
- → references · RegEntryAudit · src/registry.rs L65
- → references · AuditSummary · src/registry.rs L77

### RegAction · [src/registry.rs:146](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L146)

`src_registry_regaction` · группа 43

- → references · RegValue · src/registry.rs L26
- ← references · RegEntrySpec · src/registry.rs L152
- ← references · BackupEntry · src/registry.rs L259
- → case_of · Set · src/registry.rs L147
- → case_of · DeleteValue · src/registry.rs L148

### Set · [src/registry.rs:147](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L147)

`src_registry_regaction_set` · группа 43

- ← case_of · RegAction · src/registry.rs L146

### DeleteValue · [src/registry.rs:148](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L148)

`src_registry_regaction_deletevalue` · группа 43

- ← case_of · RegAction · src/registry.rs L146

### RegEntrySpec · [src/registry.rs:152](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L152)

`src_registry_regentryspec` · группа 1

- ← references · WorkerCommand · src/gui.rs L145
- → references · Hive · src/registry.rs L10
- → references · RegAction · src/registry.rs L146
- ← references · build_gpu_ops() · src/gpu.rs L478
- ← references · build_gpu_ops_selected() · src/gpu.rs L744
- ← references · .registry_action() · src/gui.rs L4159
- ← references · .render_tweak_card() · src/gui.rs L4356
- ← references · audit_category() · src/inspector.rs L456
- ← references · build_network_ops() · src/network.rs L532
- ← references · push_ndis_ops() · src/network.rs L519
- ← references · push_powersaving_ops() · src/network.rs L504
- ← references · ops_for_category() · src/profile.rs L631
- ← references · pending_ops() · src/profile.rs L383
- ← references · ProfileResyncPlan · src/profile.rs L138
- ← references · clock_interrupts_core0_ops() · src/tweaks.rs L259
- ← references · filter_existing_ops() · src/tweaks.rs L584
- ← references · fso_disable_ops() · src/tweaks.rs L126
- ← references · fso_enable_ops() · src/tweaks.rs L139
- ← references · game_bar_disable_ops() · src/tweaks.rs L200
- ← references · game_bar_enable_ops() · src/tweaks.rs L204
- ← references · game_bar_ops() · src/tweaks.rs L152
- ← references · game_mode_disable_ops() · src/tweaks.rs L221
- ← references · game_mode_enable_ops() · src/tweaks.rs L225
- ← references · game_mode_ops() · src/tweaks.rs L208
- ← references · hags_disable_ops() · src/tweaks.rs L239
- ← references · hags_enable_ops() · src/tweaks.rs L229
- ← references · mmcss_disable_ops() · src/tweaks.rs L306
- ← references · mmcss_enable_ops() · src/tweaks.rs L296
- ← references · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381
- ← references · mmcss_optimize_ops() · src/tweaks.rs L316
- ← references · mouse_acceleration_disable_ops() · src/tweaks.rs L410
- ← references · mpo_disable_ops() · src/tweaks.rs L107
- ← references · notifications_disable_ops() · src/tweaks.rs L421
- ← references · services_full_disable_ops() · src/tweaks.rs L280
- ← references · services_restore_defaults_ops() · src/tweaks.rs L287
- ← references · services_safe_disable_ops() · src/tweaks.rs L273
- ← references · uac_disable_ops() · src/tweaks.rs L70
- ← references · uac_enable_ops() · src/tweaks.rs L88
- ← references · win32_priority_separation_ops() · src/tweaks.rs L249
- ← references · apply_with_backup() · src/registry.rs L346
- ← references · inspect_ops() · src/registry.rs L86
- ← references · apply_and_report() · src/tweaks.rs L572
- → method · .dword() · src/registry.rs L160
- → method · .sz() · src/registry.rs L178
- → method · .delete() · src/registry.rs L196
- ← ?references · matches_live() · src/studio_pages.rs L971

### .dword() · [src/registry.rs:160](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L160)

`src_registry_regentryspec_dword` · группа 27

- ← calls · partial_failure_restores_a_zero_and_removes_new_value() · src/registry.rs L1245
- ← calls · persistent_store_refuses_missing_backup_directory_before_any_io() · src/registry.rs L1268
- ← calls · preflight_read_failure_aborts_entire_batch() · src/registry.rs L1287
- ← calls · restore_protects_later_edits_and_is_idempotent() · src/registry.rs L1296
- → references · Dword · src/registry.rs L27
- → references · Hive · src/registry.rs L10
- ← method · RegEntrySpec · src/registry.rs L152

### .sz() · [src/registry.rs:178](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L178)

`src_registry_regentryspec_sz` · группа 20

- → references · Hive · src/registry.rs L10
- ← method · RegEntrySpec · src/registry.rs L152

### .delete() · [src/registry.rs:196](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L196)

`src_registry_regentryspec_delete` · группа 4

- → references · Hive · src/registry.rs L10
- ← method · RegEntrySpec · src/registry.rs L152
- ← ?calls · session() · src/nvidia.rs L224

### RegStore · [src/registry.rs:206](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L206)

`src_registry_regstore` · группа 33

- ← implements · WindowsRegistry · src/registry.rs L224
- ← references · collect_gpu_targets() · src/diagnostics.rs L75
- ← references · collect_kernel_tweaks() · src/diagnostics.rs L25
- ← references · collect_with_store() · src/diagnostics.rs L200
- ← references · read_dword_opt() · src/diagnostics.rs L18
- ← references · audio() · src/equipment.rs L89
- ← references · displays() · src/equipment.rs L211
- ← references · endpoint() · src/equipment.rs L74
- ← references · graphics() · src/equipment.rs L131
- ← references · string() · src/equipment.rs L59
- ← references · collect_targets_from_ids() · src/gpu.rs L408
- ← references · discover_all_display_adapters() · src/gpu.rs L908
- ← references · discover_gpu_targets() · src/gpu.rs L428
- ← references · inspect_gpu_adapter() · src/gpu.rs L857
- ← references · read_service_enum_ids() · src/gpu.rs L286
- ← references · read_string() · src/gpu.rs L272
- ← references · read_vram_bytes() · src/gpu.rs L805
- ← references · resolve_gpu_target() · src/gpu.rs L362
- ← references · scan_pci_enum_ids() · src/gpu.rs L335
- ← references · audit_category() · src/inspector.rs L456
- ← references · collect_class_drivers() · src/inspector.rs L590
- ← references · collect_firmware_info() · src/inspector.rs L572
- ← references · collect_power_state() · src/inspector.rs L480
- ← references · collect_snapshot_with_store() · src/inspector.rs L694
- ← references · collect_subsystem_drivers() · src/inspector.rs L655
- ← references · read_dword() · src/inspector.rs L307
- ← references · read_str() · src/inspector.rs L293
- ← references · discover_wired_adapters() · src/network.rs L363
- ← references · moderation_change_is_valid() · src/network.rs L491
- ← references · moderation_state_with_store() · src/network.rs L457
- ← references · read_string() · src/network.rs L228
- ← references · read_u32_flex() · src/network.rs L242
- ← references · set_setting_visibility() · src/power_manager.rs L1028
- ← references · unhide_all_power_settings() · src/power_manager.rs L501
- ← references · read_hiberboot_status() · src/power.rs L200
- ← references · inspect_ops() · src/registry.rs L86
- ← references · restore_backup_file() · src/registry.rs L537
- ← references · restore_snapshot() · src/registry.rs L541
- ← references · filter_existing_ops() · src/tweaks.rs L584
- ← implements · MockRegistry · src/registry.rs L1097
- → method · .key_exists() · src/registry.rs L209
- → method · .enum_subkeys() · src/registry.rs L210
- → method · .read_value() · src/registry.rs L211
- → method · .write_value() · src/registry.rs L212
- → method · .delete_value() · src/registry.rs L220

### .PERSISTENT · [src/registry.rs:208](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L208)

`src_registry_regstore_persistent` · группа 33


### .key_exists() · [src/registry.rs:209](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L209)

`src_registry_regstore_key_exists` · группа 20

- → references · Hive · src/registry.rs L10
- ← method · RegStore · src/registry.rs L206

### .enum_subkeys() · [src/registry.rs:210](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L210)

`src_registry_regstore_enum_subkeys` · группа 20

- → references · Hive · src/registry.rs L10
- ← method · RegStore · src/registry.rs L206

### .read_value() · [src/registry.rs:211](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L211)

`src_registry_regstore_read_value` · группа 23

- → references · RegValue · src/registry.rs L26
- → references · Hive · src/registry.rs L10
- ← method · RegStore · src/registry.rs L206

### .write_value() · [src/registry.rs:212](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L212)

`src_registry_regstore_write_value` · группа 23

- → references · Hive · src/registry.rs L10
- → references · RegValue · src/registry.rs L26
- ← method · RegStore · src/registry.rs L206

### .delete_value() · [src/registry.rs:220](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L220)

`src_registry_regstore_delete_value` · группа 20

- → references · Hive · src/registry.rs L10
- ← method · RegStore · src/registry.rs L206

### WindowsRegistry · [src/registry.rs:224](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L224)

`src_registry_windowsregistry` · группа 20

- → method · .delete_value() · src/registry.rs L1035
- → implements · RegStore · src/registry.rs L206
- → method · .key_exists() · src/registry.rs L883
- → method · .enum_subkeys() · src/registry.rs L887
- → method · .read_value() · src/registry.rs L928
- → method · .write_value() · src/registry.rs L998
- ← references · read_hidden_flag() · src/power_manager.rs L711
- → method · .new() · src/registry.rs L227

### .new() · [src/registry.rs:227](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L227)

`src_registry_windowsregistry_new` · группа 27

- ← calls · persistent_store_refuses_missing_backup_directory_before_any_io() · src/registry.rs L1268
- ← method · WindowsRegistry · src/registry.rs L224

### ApplyReport · [src/registry.rs:233](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L233)

`src_registry_applyreport` · группа 1

- ← references · apply_with_backup() · src/registry.rs L346
- ← references · format_apply_summary() · src/registry.rs L657
- ← references · log_and_show_apply() · src/tweaks.rs L546
- ← ?references · set_setting_visibility() · src/power_manager.rs L1028
- ← ?references · unhide_all_power_settings() · src/power_manager.rs L501
- ← ?references · log_failures() · src/gui.rs L949

### RestoreReport · [src/registry.rs:249](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L249)

`src_registry_restorereport` · группа 1

- ← references · restore_backup_file() · src/registry.rs L537
- ← references · restore_snapshot() · src/registry.rs L541
- ← references · format_restore_summary() · src/tweaks.rs L590

### BackupEntry · [src/registry.rs:259](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L259)

`src_registry_backupentry` · группа 43

- → references · Hive · src/registry.rs L10
- → references · RegValue · src/registry.rs L26
- → references · RegAction · src/registry.rs L146
- ← references · BackupSnapshot · src/registry.rs L269

### BackupSnapshot · [src/registry.rs:269](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L269)

`src_registry_backupsnapshot` · группа 43

- ← references · WorkerCommand · src/gui.rs L145
- ← references · ExovanceGuiApp · src/gui.rs L266
- → references · BackupEntry · src/registry.rs L259
- ← references · read_backup_snapshot() · src/registry.rs L522
- ← references · restore_snapshot() · src/registry.rs L541

### sanitize_slug() · [src/registry.rs:276](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L276)

`src_registry_sanitize_slug` · группа 14

- ← calls · unique_backup_path() · src/registry.rs L299

### unique_backup_path() · [src/registry.rs:299](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L299)

`src_registry_unique_backup_path` · группа 14

- ← calls · apply_with_backup() · src/registry.rs L346
- → calls · sanitize_slug() · src/registry.rs L276

### guard_target() · [src/registry.rs:319](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L319)

`src_registry_guard_target` · группа 14

- ← calls · apply_with_backup() · src/registry.rs L346
- ← calls · restore_snapshot() · src/registry.rs L541
- ← ?calls · protected_settings_cannot_be_restored_by_a_backup() · src/registry.rs L1235

### apply_with_backup() · [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

`src_registry_apply_with_backup` · группа 0

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · dashboard_counts_shared_keys_once_and_uses_llc() · src/inspector.rs L1062
- ← calls · mmcss_audio_and_standard_have_separate_match_counts() · src/inspector.rs L1090
- ← calls · set_setting_visibility() · src/power_manager.rs L1028
- ← calls · unhide_all_power_settings() · src/power_manager.rs L501
- → calls · guard_target() · src/registry.rs L319
- → calls · .read_value() · src/registry.rs L1162
- → calls · unique_backup_path() · src/registry.rs L299
- → calls · .write_value() · src/registry.rs L1174
- → calls · .delete_value() · src/registry.rs L1196
- → calls · restore_backup_file() · src/registry.rs L537
- ← calls · apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() · src/registry.rs L1317
- ← calls · partial_failure_restores_a_zero_and_removes_new_value() · src/registry.rs L1245
- ← calls · persistent_store_refuses_missing_backup_directory_before_any_io() · src/registry.rs L1268
- ← calls · restore_protects_later_edits_and_is_idempotent() · src/registry.rs L1296
- ← calls · write_without_create_key_fails_when_missing() · src/registry.rs L1406
- ← calls · apply_and_report() · src/tweaks.rs L572
- ← calls · llc_v5_mouse_acceleration_and_notifications_presets_match() · src/tweaks.rs L1363
- ← calls · mpo_workaround_uses_only_two_existing_display_keys() · src/tweaks.rs L1155
- ← calls · run_services() · src/tweaks.rs L973
- → references · ApplyReport · src/registry.rs L233
- → references · S · внешний символ
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() · src/gpu.rs L1334
- ← ?calls · apply_gpu_action() · src/gpu.rs L1017
- ← ?calls · create_key_false_fails_if_class_key_missing() · src/gpu.rs L1277
- ← ?calls · gpu_selected_subset_and_live_inspection_work() · src/gpu.rs L1287
- ← ?calls · nvidia_and_amd_preset_counts_and_sdma_fix() · src/gpu.rs L1160
- ← ?calls · apply_network_mode() · src/network.rs L623
- ← ?calls · llc_keeps_rsc_and_uso_enabled_and_power_changes_separate() · src/network.rs L1054
- ← ?calls · realtek_moderation_requires_driver_support_and_rechecks_after_reload() · src/network.rs L817
- ← ?calls · audio_profile_restores_only_changed_values_and_refuses_unreadable_targets() · src/profile.rs L951
- ← ?calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- ← ?calls · exact_llc_mode_is_preserved_when_power_saving_is_off() · src/profile.rs L861
- ← ?calls · profile_ignores_replacement_and_ambiguous_adapters() · src/profile.rs L756
- ← ?calls · retired_esports_profile_cannot_change_network_settings() · src/profile.rs L908
- ← ?calls · same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() · src/profile.rs L876
- ← ?calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- ← ?calls · isolated_hkcu_backup_readback_and_restore_absent_vs_zero() · src/win_sandbox.rs L64
- ← ?calls · preflight_read_failure_aborts_entire_batch() · src/registry.rs L1287

### read_backup_snapshot() · [src/registry.rs:522](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L522)

`src_registry_read_backup_snapshot` · группа 21

- ← calls · .render_recovery() · src/gui.rs L5791
- ← calls · collect_backups() · src/inspector.rs L544
- ← calls · restore_backup_file() · src/registry.rs L537
- → references · BackupSnapshot · src/registry.rs L269
- ← ?calls · isolated_hkcu_backup_readback_and_restore_absent_vs_zero() · src/win_sandbox.rs L64

### restore_backup_file() · [src/registry.rs:537](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L537)

`src_registry_restore_backup_file` · группа 21

- ← calls · all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() · src/gpu.rs L1334
- ← calls · apply_with_backup() · src/registry.rs L346
- ← calls · apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() · src/registry.rs L1317
- → calls · read_backup_snapshot() · src/registry.rs L522
- → calls · restore_snapshot() · src/registry.rs L541
- ← calls · restore_protects_later_edits_and_is_idempotent() · src/registry.rs L1296
- ← calls · run_rollback_menu() · src/tweaks.rs L604
- → references · RestoreReport · src/registry.rs L249
- → references · RegStore · src/registry.rs L206
- ← ?calls · isolated_hkcu_backup_readback_and_restore_absent_vs_zero() · src/win_sandbox.rs L64

### restore_snapshot() · [src/registry.rs:541](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L541)

`src_registry_restore_snapshot` · группа 0

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · restore_backup_file() · src/registry.rs L537
- → calls · guard_target() · src/registry.rs L319
- → calls · .read_value() · src/registry.rs L1162
- → calls · .write_value() · src/registry.rs L1174
- → calls · .delete_value() · src/registry.rs L1196
- → references · RestoreReport · src/registry.rs L249
- → references · BackupSnapshot · src/registry.rs L269
- → references · RegStore · src/registry.rs L206
- ← ?calls · legacy_snapshot_remains_readable_but_incomplete_v2_is_rejected() · src/registry.rs L1275

### collect_backups() · [src/registry.rs:616](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L616)

`src_registry_collect_backups` · группа 14

- ← calls · list_session_backups() · src/registry.rs L646

### list_session_backups() · [src/registry.rs:646](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L646)

`src_registry_list_session_backups` · группа 14

- ← calls · collect_backups() · src/inspector.rs L544
- ← calls · apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() · src/registry.rs L1317
- → calls · collect_backups() · src/registry.rs L616
- ← calls · run_rollback_menu() · src/tweaks.rs L604

### format_apply_summary() · [src/registry.rs:657](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L657)

`src_registry_format_apply_summary` · группа 10

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- ← calls · log_and_show_apply() · src/tweaks.rs L546
- → references · ApplyReport · src/registry.rs L233
- ← ?calls · apply_gpu_action() · src/gpu.rs L1017
- ← ?calls · apply_network_mode() · src/network.rs L623
- ← ?calls · apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() · src/registry.rs L1317

### REG_TYPE_SZ · [src/registry.rs:684](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L684)

`src_registry_reg_type_sz` · группа 14


### REG_TYPE_EXPAND_SZ · [src/registry.rs:686](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L686)

`src_registry_reg_type_expand_sz` · группа 14


### REG_TYPE_BINARY · [src/registry.rs:688](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L688)

`src_registry_reg_type_binary` · группа 14


### REG_TYPE_DWORD · [src/registry.rs:690](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L690)

`src_registry_reg_type_dword` · группа 14


### REG_TYPE_MULTI_SZ · [src/registry.rs:692](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L692)

`src_registry_reg_type_multi_sz` · группа 14


### REG_TYPE_QWORD · [src/registry.rs:694](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L694)

`src_registry_reg_type_qword` · группа 14


### encode_utf16_sz() · [src/registry.rs:697](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L697)

`src_registry_encode_utf16_sz` · группа 23

- ← calls · encode_reg_value() · src/registry.rs L750

### encode_utf16_multi_sz() · [src/registry.rs:705](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L705)

`src_registry_encode_utf16_multi_sz` · группа 23

- ← calls · encode_reg_value() · src/registry.rs L750

### decode_utf16_sz() · [src/registry.rs:719](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L719)

`src_registry_decode_utf16_sz` · группа 23

- ← calls · decode_reg_value() · src/registry.rs L762

### decode_utf16_multi_sz() · [src/registry.rs:734](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L734)

`src_registry_decode_utf16_multi_sz` · группа 23

- ← calls · decode_reg_value() · src/registry.rs L762

### encode_reg_value() · [src/registry.rs:750](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L750)

`src_registry_encode_reg_value` · группа 23

- → calls · encode_utf16_sz() · src/registry.rs L697
- → calls · encode_utf16_multi_sz() · src/registry.rs L705
- ← calls · utf16_roundtrip_for_sz_and_multi_sz() · src/registry.rs L1210
- ← calls · .write_value() · src/registry.rs L998
- → references · RegValue · src/registry.rs L26

### decode_reg_value() · [src/registry.rs:762](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L762)

`src_registry_decode_reg_value` · группа 23

- → calls · decode_utf16_sz() · src/registry.rs L719
- → calls · decode_utf16_multi_sz() · src/registry.rs L734
- ← calls · .read_value() · src/registry.rs L928
- → references · Dword · src/registry.rs L27
- → references · Qword · src/registry.rs L28
- → references · ExpandString · src/registry.rs L30
- → references · MultiString · src/registry.rs L31
- → references · Binary · src/registry.rs L32
- → references · RegValue · src/registry.rs L26
- ← ?calls · utf16_roundtrip_for_sz_and_multi_sz() · src/registry.rs L1210

### OwnedHkey · [src/registry.rs:805](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L805)

`src_registry_ownedhkey` · группа 20

- ← references · open_key() · src/registry.rs L828
- ← references · create_key() · src/registry.rs L854
- → references · HKEY · внешний символ
- → method · .drop() · src/registry.rs L808

### .drop() · [src/registry.rs:808](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L808)

`src_registry_ownedhkey_drop` · группа 20

- ← method · OwnedHkey · src/registry.rs L805

### root_hkey() · [src/registry.rs:817](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L817)

`src_registry_root_hkey` · группа 20

- ← calls · create_key() · src/registry.rs L854
- ← calls · open_key() · src/registry.rs L828
- → references · Hive · src/registry.rs L10
- → references · HKEY · внешний символ

### to_wide() · [src/registry.rs:824](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L824)

`src_registry_to_wide` · группа 20

- ← calls · create_key() · src/registry.rs L854
- ← calls · open_key() · src/registry.rs L828
- ← calls · .delete_value() · src/registry.rs L1035
- ← calls · .read_value() · src/registry.rs L928
- ← calls · .write_value() · src/registry.rs L998
- ← ?calls · relaunch_as_admin() · src/host.rs L137

### open_key() · [src/registry.rs:828](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L828)

`src_registry_open_key` · группа 20

- → references · OwnedHkey · src/registry.rs L805
- → calls · to_wide() · src/registry.rs L824
- → calls · root_hkey() · src/registry.rs L817
- ← calls · .delete_value() · src/registry.rs L1035
- ← calls · .enum_subkeys() · src/registry.rs L887
- ← calls · .key_exists() · src/registry.rs L883
- ← calls · .read_value() · src/registry.rs L928
- ← calls · .write_value() · src/registry.rs L998
- → references · REG_SAM_FLAGS · внешний символ
- → references · Hive · src/registry.rs L10

### create_key() · [src/registry.rs:854](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L854)

`src_registry_create_key` · группа 20

- → references · OwnedHkey · src/registry.rs L805
- → calls · to_wide() · src/registry.rs L824
- → calls · root_hkey() · src/registry.rs L817
- ← calls · .write_value() · src/registry.rs L998
- → references · REG_SAM_FLAGS · внешний символ
- → references · Hive · src/registry.rs L10

### .key_exists() · [src/registry.rs:883](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L883)

`src_registry_windowsregistry_key_exists` · группа 20

- → references · Hive · src/registry.rs L10
- ← method · WindowsRegistry · src/registry.rs L224
- → calls · open_key() · src/registry.rs L828

### .enum_subkeys() · [src/registry.rs:887](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L887)

`src_registry_windowsregistry_enum_subkeys` · группа 20

- → references · Hive · src/registry.rs L10
- ← method · WindowsRegistry · src/registry.rs L224
- → calls · open_key() · src/registry.rs L828

### .read_value() · [src/registry.rs:928](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L928)

`src_registry_windowsregistry_read_value` · группа 20

- → references · RegValue · src/registry.rs L26
- → references · Hive · src/registry.rs L10
- ← method · WindowsRegistry · src/registry.rs L224
- → calls · open_key() · src/registry.rs L828
- → calls · to_wide() · src/registry.rs L824
- → calls · decode_reg_value() · src/registry.rs L762

### .write_value() · [src/registry.rs:998](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L998)

`src_registry_windowsregistry_write_value` · группа 20

- → references · Hive · src/registry.rs L10
- → references · RegValue · src/registry.rs L26
- ← method · WindowsRegistry · src/registry.rs L224
- → calls · create_key() · src/registry.rs L854
- → calls · open_key() · src/registry.rs L828
- → calls · encode_reg_value() · src/registry.rs L750
- → calls · to_wide() · src/registry.rs L824

### .delete_value() · [src/registry.rs:1035](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1035)

`src_registry_windowsregistry_delete_value` · группа 20

- → references · Hive · src/registry.rs L10
- ← method · WindowsRegistry · src/registry.rs L224
- → calls · open_key() · src/registry.rs L828
- → calls · to_wide() · src/registry.rs L824

### MockKey · [src/registry.rs:1090](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1090)

`src_registry_mockkey` · группа 23

- → references · RegValue · src/registry.rs L26
- ← references · MockRegistry · src/registry.rs L1097

### MockRegistry · [src/registry.rs:1097](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1097)

`src_registry_mockregistry` · группа 0

- → references · Hive · src/registry.rs L10
- → references · MockKey · src/registry.rs L1090
- ← references · seed_gpu() · src/gpu.rs L1127
- ← references · seed_adapter() · src/network.rs L779
- ← references · seed_nvidia_pc() · src/profile.rs L673
- ← references · snapshot() · src/profile.rs L856
- ← references · wired_pc() · src/profile.rs L840
- → implements · RegStore · src/registry.rs L206
- → method · .new() · src/registry.rs L1104
- → method · .seed_key() · src/registry.rs L1108
- → method · .seed() · src/registry.rs L1123
- → method · .key_exists() · src/registry.rs L1135
- → method · .enum_subkeys() · src/registry.rs L1140
- → method · .read_value() · src/registry.rs L1162
- → method · .write_value() · src/registry.rs L1174
- → method · .delete_value() · src/registry.rs L1196

### .new() · [src/registry.rs:1104](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1104)

`src_registry_mockregistry_new` · группа 27

- ← calls · apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() · src/registry.rs L1317
- ← calls · inspect_ops_distinguishes_applied_drift_and_not_applied() · src/registry.rs L1430
- ← calls · legacy_snapshot_remains_readable_but_incomplete_v2_is_rejected() · src/registry.rs L1275
- ← calls · mock_enum_subkeys_is_case_insensitive_and_unique() · src/registry.rs L1421
- ← calls · partial_failure_restores_a_zero_and_removes_new_value() · src/registry.rs L1245
- ← calls · preflight_read_failure_aborts_entire_batch() · src/registry.rs L1287
- ← calls · restore_protects_later_edits_and_is_idempotent() · src/registry.rs L1296
- ← calls · write_without_create_key_fails_when_missing() · src/registry.rs L1406
- ← method · MockRegistry · src/registry.rs L1097

### .seed_key() · [src/registry.rs:1108](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1108)

`src_registry_mockregistry_seed_key` · группа 0

- ← calls · mock_enum_subkeys_is_case_insensitive_and_unique() · src/registry.rs L1421
- ← calls · .seed() · src/registry.rs L1123
- ← calls · .write_value() · src/registry.rs L1174
- → references · Hive · src/registry.rs L10
- ← method · MockRegistry · src/registry.rs L1097

### .seed() · [src/registry.rs:1123](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1123)

`src_registry_mockregistry_seed` · группа 27

- ← calls · apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() · src/registry.rs L1317
- ← calls · inspect_ops_distinguishes_applied_drift_and_not_applied() · src/registry.rs L1430
- → calls · .seed_key() · src/registry.rs L1108
- ← calls · partial_failure_restores_a_zero_and_removes_new_value() · src/registry.rs L1245
- ← calls · restore_protects_later_edits_and_is_idempotent() · src/registry.rs L1296
- → references · Hive · src/registry.rs L10
- → references · RegValue · src/registry.rs L26
- ← method · MockRegistry · src/registry.rs L1097

### .PERSISTENT · [src/registry.rs:1134](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1134)

`src_registry_mockregistry_persistent` · группа 0


### .key_exists() · [src/registry.rs:1135](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1135)

`src_registry_mockregistry_key_exists` · группа 20

- → references · Hive · src/registry.rs L10
- ← method · MockRegistry · src/registry.rs L1097

### .enum_subkeys() · [src/registry.rs:1140](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1140)

`src_registry_mockregistry_enum_subkeys` · группа 27

- ← calls · mock_enum_subkeys_is_case_insensitive_and_unique() · src/registry.rs L1421
- → references · Hive · src/registry.rs L10
- ← method · MockRegistry · src/registry.rs L1097

### .read_value() · [src/registry.rs:1162](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1162)

`src_registry_mockregistry_read_value` · группа 0

- ← calls · apply_with_backup() · src/registry.rs L346
- ← calls · inspect_ops() · src/registry.rs L86
- ← calls · restore_snapshot() · src/registry.rs L541
- → references · RegValue · src/registry.rs L26
- → references · Hive · src/registry.rs L10
- ← method · MockRegistry · src/registry.rs L1097

### .write_value() · [src/registry.rs:1174](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1174)

`src_registry_mockregistry_write_value` · группа 0

- ← calls · apply_with_backup() · src/registry.rs L346
- → calls · .seed_key() · src/registry.rs L1108
- ← calls · restore_snapshot() · src/registry.rs L541
- → references · Hive · src/registry.rs L10
- → references · RegValue · src/registry.rs L26
- ← method · MockRegistry · src/registry.rs L1097

### .delete_value() · [src/registry.rs:1196](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1196)

`src_registry_mockregistry_delete_value` · группа 0

- ← calls · apply_with_backup() · src/registry.rs L346
- ← calls · restore_snapshot() · src/registry.rs L541
- → references · Hive · src/registry.rs L10
- ← method · MockRegistry · src/registry.rs L1097

### utf16_roundtrip_for_sz_and_multi_sz() · [src/registry.rs:1210](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1210)

`src_registry_utf16_roundtrip_for_sz_and_multi_sz` · группа 23

- → calls · encode_reg_value() · src/registry.rs L750
- → references · MultiString · src/registry.rs L31
- → ?calls · decode_reg_value() · src/registry.rs L762

### protected_settings_cannot_be_restored_by_a_backup() · [src/registry.rs:1235](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1235)

`src_registry_protected_settings_cannot_be_restored_by_a_backup` · группа 14

- → ?calls · guard_target() · src/registry.rs L319

### partial_failure_restores_a_zero_and_removes_new_value() · [src/registry.rs:1245](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1245)

`src_registry_partial_failure_restores_a_zero_and_removes_new_value` · группа 27

- → calls · .new() · src/registry.rs L1104
- → calls · .seed() · src/registry.rs L1123
- → calls · .dword() · src/registry.rs L160
- → calls · apply_with_backup() · src/registry.rs L346
- → references · Dword · src/registry.rs L27

### persistent_store_refuses_missing_backup_directory_before_any_io() · [src/registry.rs:1268](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1268)

`src_registry_persistent_store_refuses_missing_backup_directory_before_any_io` · группа 27

- → calls · .dword() · src/registry.rs L160
- → calls · apply_with_backup() · src/registry.rs L346
- → calls · .new() · src/registry.rs L227

### legacy_snapshot_remains_readable_but_incomplete_v2_is_rejected() · [src/registry.rs:1275](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1275)

`src_registry_legacy_snapshot_remains_readable_but_incomplete_v2_is_rejected` · группа 27

- → calls · .new() · src/registry.rs L1104
- → ?calls · restore_snapshot() · src/registry.rs L541

### preflight_read_failure_aborts_entire_batch() · [src/registry.rs:1287](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1287)

`src_registry_preflight_read_failure_aborts_entire_batch` · группа 27

- → calls · .new() · src/registry.rs L1104
- → calls · .dword() · src/registry.rs L160
- → ?calls · apply_with_backup() · src/registry.rs L346

### restore_protects_later_edits_and_is_idempotent() · [src/registry.rs:1296](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1296)

`src_registry_restore_protects_later_edits_and_is_idempotent` · группа 27

- → calls · .new() · src/registry.rs L1104
- → calls · .dword() · src/registry.rs L160
- → calls · apply_with_backup() · src/registry.rs L346
- → calls · .seed() · src/registry.rs L1123
- → calls · restore_backup_file() · src/registry.rs L537
- → references · Dword · src/registry.rs L27

### apply_with_backup_and_restore_roundtrips_created_updated_and_deleted() · [src/registry.rs:1317](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1317)

`src_registry_apply_with_backup_and_restore_roundtrips_created_updated_and_deleted` · группа 27

- → calls · .new() · src/registry.rs L1104
- → calls · .seed() · src/registry.rs L1123
- → calls · apply_with_backup() · src/registry.rs L346
- → calls · list_session_backups() · src/registry.rs L646
- → calls · restore_backup_file() · src/registry.rs L537
- → references · Dword · src/registry.rs L27
- → ?calls · format_apply_summary() · src/registry.rs L657

### write_without_create_key_fails_when_missing() · [src/registry.rs:1406](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1406)

`src_registry_write_without_create_key_fails_when_missing` · группа 27

- → calls · .new() · src/registry.rs L1104
- → calls · apply_with_backup() · src/registry.rs L346

### mock_enum_subkeys_is_case_insensitive_and_unique() · [src/registry.rs:1421](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1421)

`src_registry_mock_enum_subkeys_is_case_insensitive_and_unique` · группа 27

- → calls · .new() · src/registry.rs L1104
- → calls · .seed_key() · src/registry.rs L1108
- → calls · .enum_subkeys() · src/registry.rs L1140

### inspect_ops_distinguishes_applied_drift_and_not_applied() · [src/registry.rs:1430](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L1430)

`src_registry_inspect_ops_distinguishes_applied_drift_and_not_applied` · группа 27

- → calls · .new() · src/registry.rs L1104
- → calls · .seed() · src/registry.rs L1123
- → calls · inspect_ops() · src/registry.rs L86
- → calls · summarize_audit() · src/registry.rs L129
- → references · Dword · src/registry.rs L27
