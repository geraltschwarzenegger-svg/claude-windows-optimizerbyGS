# src/gpu.rs

Поиск PCI и веток классов драйвера. Наборы ключей NVIDIA и AMD. Отдельно от DRS.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/registry.rs (15), src/ui.rs (3), src/journal.rs (2), src/model.rs (2)

**Входящие явные связи** · src/gui.rs (7), src/inspector.rs (5), src/profile.rs (5), src/diagnostics.rs (2), src/main.rs (1), src/studio_pages.rs (1)

**Требуют проверки** · src/registry.rs (8), src/gui.rs (1), src/llc_parity.rs (1)

## Действия

- Железо · Модель NVIDIA · «Переустановить / Обновить драйвер / Собрать и поставить» — Частично
- Железо · GPU Studio — Studio

## Пройденные тесты этого файла

- ‘gpu::tests::all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback’
- ‘gpu::tests::create_key_false_fails_if_class_key_missing’
- ‘gpu::tests::discovers_targets_from_service_enum_and_pci_fallback’
- ‘gpu::tests::driver_versions_do_not_split_unicode_or_accept_non_numeric_suffixes’
- ‘gpu::tests::gpu_selected_subset_and_live_inspection_work’
- ‘gpu::tests::nvidia_and_amd_preset_counts_and_sdma_fix’
- ‘gpu::tests::rejects_invalid_or_guessed_class_keys’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### gpu.rs · [src/gpu.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1)

`src_gpu` · группа 10


### DISPLAY_CLASS_GUID · [src/gpu.rs:14](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L14)

`src_gpu_display_class_guid` · группа 10


### ENUM_PREFIX · [src/gpu.rs:15](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L15)

`src_gpu_enum_prefix` · группа 10


### CLASS_PREFIX · [src/gpu.rs:16](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L16)

`src_gpu_class_prefix` · группа 10


### NV_ENUM_KEY · [src/gpu.rs:17](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L17)

`src_gpu_nv_enum_key` · группа 10


### AMD_ENUM_KEY · [src/gpu.rs:18](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L18)

`src_gpu_amd_enum_key` · группа 10


### GpuVendor · [src/gpu.rs:21](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L21)

`src_gpu_gpuvendor` · группа 10

- ← references · GpuTarget · src/gpu.rs L36
- ← references · collect_targets_from_ids() · src/gpu.rs L408
- ← references · detect_vendor_from_pnp_id() · src/gpu.rs L241
- ← references · discover_gpu_targets() · src/gpu.rs L428
- ← references · resolve_gpu_target() · src/gpu.rs L362
- ← references · scan_pci_enum_ids() · src/gpu.rs L335
- ← references · apply_gpu_action() · src/gpu.rs L1017
- ← references · build_gpu_ops() · src/gpu.rs L478
- ← references · build_gpu_ops_selected() · src/gpu.rs L744
- ← references · classify_gpu_key() · src/gpu.rs L567
- ← references · gpu_entries() · src/gpu.rs L559
- ← references · gpu_key_description() · src/gpu.rs L654
- ← references · select_target() · src/gpu.rs L973
- ← references · .render_gpu_table() · src/gui.rs L3846
- → case_of · Nvidia · src/gpu.rs L22
- → case_of · Amd · src/gpu.rs L23
- → method · .label() · src/gpu.rs L27

### Nvidia · [src/gpu.rs:22](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L22)

`src_gpu_gpuvendor_nvidia` · группа 10

- ← case_of · GpuVendor · src/gpu.rs L21

### Amd · [src/gpu.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L23)

`src_gpu_gpuvendor_amd` · группа 10

- ← case_of · GpuVendor · src/gpu.rs L21

### .label() · [src/gpu.rs:27](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L27)

`src_gpu_gpuvendor_label` · группа 10

- ← method · GpuVendor · src/gpu.rs L21

### GpuTarget · [src/gpu.rs:36](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L36)

`src_gpu_gputarget` · группа 10

- ← references · GpuAdapterDetails · src/gpu.rs L776
- → references · GpuVendor · src/gpu.rs L21
- ← references · collect_targets_from_ids() · src/gpu.rs L408
- ← references · discover_gpu_targets() · src/gpu.rs L428
- ← references · resolve_gpu_target() · src/gpu.rs L362
- ← references · select_target() · src/gpu.rs L973
- ← references · gpu_menu_title() · src/gpu.rs L961
- ← references · inspect_gpu_adapter() · src/gpu.rs L857
- ← ?references · WorkerCommand · src/gui.rs L145

### NVIDIA_GPU_OPTIMIZE · [src/gpu.rs:44](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L44)

`src_gpu_nvidia_gpu_optimize` · группа 10


### AMD_GPU_OPTIMIZE · [src/gpu.rs:116](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L116)

`src_gpu_amd_gpu_optimize` · группа 10


### AMD_LEGACY_TYPO_NAME · [src/gpu.rs:239](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L239)

`src_gpu_amd_legacy_typo_name` · группа 10


### detect_vendor_from_pnp_id() · [src/gpu.rs:241](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L241)

`src_gpu_detect_vendor_from_pnp_id` · группа 10

- ← calls · resolve_gpu_target() · src/gpu.rs L362
- → references · GpuVendor · src/gpu.rs L21

### is_valid_display_driver_rel() · [src/gpu.rs:252](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L252)

`src_gpu_is_valid_display_driver_rel` · группа 10

- ← calls · is_valid_gpu_class_subkey() · src/gpu.rs L261
- ← calls · resolve_gpu_target() · src/gpu.rs L362

### is_valid_gpu_class_subkey() · [src/gpu.rs:261](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L261)

`src_gpu_is_valid_gpu_class_subkey` · группа 10

- ← calls · build_gpu_ops() · src/gpu.rs L478
- ← calls · build_gpu_ops_selected() · src/gpu.rs L744
- → calls · is_valid_display_driver_rel() · src/gpu.rs L252
- ← ?calls · rejects_invalid_or_guessed_class_keys() · src/gpu.rs L1219

### read_string() · [src/gpu.rs:272](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L272)

`src_gpu_read_string` · группа 33

- ← calls · discover_all_display_adapters() · src/gpu.rs L908
- ← calls · inspect_gpu_adapter() · src/gpu.rs L857
- ← calls · read_service_enum_ids() · src/gpu.rs L286
- ← calls · resolve_gpu_target() · src/gpu.rs L362
- → references · RegStore · src/registry.rs L206

### read_service_enum_ids() · [src/gpu.rs:286](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L286)

`src_gpu_read_service_enum_ids` · группа 33

- ← calls · discover_gpu_targets() · src/gpu.rs L428
- → calls · read_string() · src/gpu.rs L272
- → references · RegStore · src/registry.rs L206

### active_display_device_prefixes() · [src/gpu.rs:305](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L305)

`src_gpu_active_display_device_prefixes` · группа 10

- ← calls · discover_gpu_targets() · src/gpu.rs L428

### scan_pci_enum_ids() · [src/gpu.rs:335](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L335)

`src_gpu_scan_pci_enum_ids` · группа 10

- ← calls · discover_gpu_targets() · src/gpu.rs L428
- → references · GpuVendor · src/gpu.rs L21
- → references · RegStore · src/registry.rs L206

### resolve_gpu_target() · [src/gpu.rs:362](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L362)

`src_gpu_resolve_gpu_target` · группа 10

- ← calls · collect_targets_from_ids() · src/gpu.rs L408
- → calls · detect_vendor_from_pnp_id() · src/gpu.rs L241
- → calls · read_string() · src/gpu.rs L272
- → calls · is_valid_display_driver_rel() · src/gpu.rs L252
- → calls · clean() · src/model.rs L73
- → references · GpuTarget · src/gpu.rs L36
- → references · GpuVendor · src/gpu.rs L21
- → references · RegStore · src/registry.rs L206

### collect_targets_from_ids() · [src/gpu.rs:408](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L408)

`src_gpu_collect_targets_from_ids` · группа 10

- → calls · resolve_gpu_target() · src/gpu.rs L362
- ← calls · discover_gpu_targets() · src/gpu.rs L428
- → references · GpuTarget · src/gpu.rs L36
- → references · GpuVendor · src/gpu.rs L21
- → references · RegStore · src/registry.rs L206

### discover_gpu_targets() · [src/gpu.rs:428](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L428)

`src_gpu_discover_gpu_targets` · группа 10

- ← calls · collect_gpu_targets() · src/diagnostics.rs L75
- ← calls · apply_gpu_action() · src/gpu.rs L1017
- → calls · collect_targets_from_ids() · src/gpu.rs L408
- → calls · read_service_enum_ids() · src/gpu.rs L286
- → calls · scan_pci_enum_ids() · src/gpu.rs L335
- → calls · active_display_device_prefixes() · src/gpu.rs L305
- ← calls · discovers_targets_from_service_enum_and_pci_fallback() · src/gpu.rs L1239
- ← calls · run_gpu_menu() · src/gpu.rs L1072
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · GpuTarget · src/gpu.rs L36
- → references · GpuVendor · src/gpu.rs L21
- → references · RegStore · src/registry.rs L206

### build_gpu_ops() · [src/gpu.rs:478](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L478)

`src_gpu_build_gpu_ops` · группа 10

- ← calls · apply_gpu_action() · src/gpu.rs L1017
- → calls · is_valid_gpu_class_subkey() · src/gpu.rs L261
- ← calls · create_key_false_fails_if_class_key_missing() · src/gpu.rs L1277
- ← calls · inspect_gpu_adapter() · src/gpu.rs L857
- ← calls · nvidia_and_amd_preset_counts_and_sdma_fix() · src/gpu.rs L1160
- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- ← calls · profile_ignores_replacement_and_ambiguous_adapters() · src/profile.rs L756
- ← calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- → references · RegEntrySpec · src/registry.rs L152
- → references · GpuVendor · src/gpu.rs L21
- ← ?calls · rejects_invalid_or_guessed_class_keys() · src/gpu.rs L1219

### GpuKeyGroup · [src/gpu.rs:520](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L520)

`src_gpu_gpukeygroup` · группа 36

- ← references · ExovanceGuiApp · src/gui.rs L266
- ← references · classify_gpu_key() · src/gpu.rs L567
- → case_of · PowerMizerAndPStates · src/gpu.rs L521
- → case_of · PowerAndClockGating · src/gpu.rs L522
- → case_of · FlipAndDisplay · src/gpu.rs L523
- → case_of · PcieAndMemory · src/gpu.rs L524
- → case_of · TelemetryAndLogs · src/gpu.rs L525
- → case_of · RmAndAdvanced · src/gpu.rs L526
- → method · .label() · src/gpu.rs L540

### PowerMizerAndPStates · [src/gpu.rs:521](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L521)

`src_gpu_gpukeygroup_powermizerandpstates` · группа 36

- ← case_of · GpuKeyGroup · src/gpu.rs L520

### PowerAndClockGating · [src/gpu.rs:522](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L522)

`src_gpu_gpukeygroup_powerandclockgating` · группа 36

- ← case_of · GpuKeyGroup · src/gpu.rs L520

### FlipAndDisplay · [src/gpu.rs:523](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L523)

`src_gpu_gpukeygroup_flipanddisplay` · группа 36

- ← case_of · GpuKeyGroup · src/gpu.rs L520

### PcieAndMemory · [src/gpu.rs:524](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L524)

`src_gpu_gpukeygroup_pcieandmemory` · группа 36

- ← case_of · GpuKeyGroup · src/gpu.rs L520

### TelemetryAndLogs · [src/gpu.rs:525](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L525)

`src_gpu_gpukeygroup_telemetryandlogs` · группа 36

- ← case_of · GpuKeyGroup · src/gpu.rs L520

### RmAndAdvanced · [src/gpu.rs:526](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L526)

`src_gpu_gpukeygroup_rmandadvanced` · группа 36

- ← case_of · GpuKeyGroup · src/gpu.rs L520

### .ALL · [src/gpu.rs:531](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L531)

`src_gpu_gpukeygroup_all` · группа 36


### .label() · [src/gpu.rs:540](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L540)

`src_gpu_gpukeygroup_label` · группа 36

- ← method · GpuKeyGroup · src/gpu.rs L520

### gpu_entries() · [src/gpu.rs:559](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L559)

`src_gpu_gpu_entries` · группа 10

- ← calls · all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() · src/gpu.rs L1334
- ← calls · build_gpu_ops_selected() · src/gpu.rs L744
- → references · GpuVendor · src/gpu.rs L21
- ← ?calls · compare_devices() · src/llc_parity.rs L108

### classify_gpu_key() · [src/gpu.rs:567](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L567)

`src_gpu_classify_gpu_key` · группа 10

- ← calls · all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() · src/gpu.rs L1334
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .render_gpu_table() · src/gui.rs L3846
- → references · GpuVendor · src/gpu.rs L21
- → references · GpuKeyGroup · src/gpu.rs L520

### gpu_key_description() · [src/gpu.rs:654](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L654)

`src_gpu_gpu_key_description` · группа 10

- ← calls · .render_gpu_table() · src/gui.rs L3846
- → references · GpuVendor · src/gpu.rs L21
- ← ?calls · all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() · src/gpu.rs L1334

### build_gpu_ops_selected() · [src/gpu.rs:744](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L744)

`src_gpu_build_gpu_ops_selected` · группа 10

- ← calls · all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() · src/gpu.rs L1334
- → calls · is_valid_gpu_class_subkey() · src/gpu.rs L261
- → calls · gpu_entries() · src/gpu.rs L559
- ← calls · gpu_selected_subset_and_live_inspection_work() · src/gpu.rs L1287
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · reconcile() · src/profile.rs L401
- → references · RegEntrySpec · src/registry.rs L152
- → references · GpuVendor · src/gpu.rs L21

### GpuAdapterDetails · [src/gpu.rs:776](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L776)

`src_gpu_gpuadapterdetails` · группа 28

- → references · GpuTarget · src/gpu.rs L36
- ← references · FullPcSnapshot · src/inspector.rs L220
- ← references · find_live_gpu() · src/profile.rs L196
- ← references · inspect_gpu_adapter() · src/gpu.rs L857
- → ?references · AuditSummary · src/registry.rs L77
- → ?references · RegEntryAudit · src/registry.rs L65

### DisplayAdapterSummary · [src/gpu.rs:792](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L792)

`src_gpu_displayadaptersummary` · группа 12

- ← references · discover_all_display_adapters() · src/gpu.rs L908
- ← references · FullPcSnapshot · src/inspector.rs L220

### read_vram_bytes() · [src/gpu.rs:805](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L805)

`src_gpu_read_vram_bytes` · группа 33

- ← calls · discover_all_display_adapters() · src/gpu.rs L908
- ← calls · inspect_gpu_adapter() · src/gpu.rs L857
- → references · RegStore · src/registry.rs L206

### format_nvidia_driver_version() · [src/gpu.rs:839](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L839)

`src_gpu_format_nvidia_driver_version` · группа 33

- ← calls · discover_all_display_adapters() · src/gpu.rs L908
- ← calls · inspect_gpu_adapter() · src/gpu.rs L857
- ← calls · .hardware() · src/studio_pages.rs L336
- ← ?calls · driver_versions_do_not_split_unicode_or_accept_non_numeric_suffixes() · src/gpu.rs L1208

### inspect_gpu_adapter() · [src/gpu.rs:857](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L857)

`src_gpu_inspect_gpu_adapter` · группа 33

- ← calls · collect_gpu_targets() · src/diagnostics.rs L75
- ← calls · gpu_selected_subset_and_live_inspection_work() · src/gpu.rs L1287
- → calls · read_string() · src/gpu.rs L272
- → calls · format_nvidia_driver_version() · src/gpu.rs L839
- → calls · read_vram_bytes() · src/gpu.rs L805
- → calls · build_gpu_ops() · src/gpu.rs L478
- → calls · inspect_ops() · src/registry.rs L86
- → calls · summarize_audit() · src/registry.rs L129
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · GpuTarget · src/gpu.rs L36
- → references · RegStore · src/registry.rs L206
- → references · GpuAdapterDetails · src/gpu.rs L776
- ← ?calls · all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() · src/gpu.rs L1334

### discover_all_display_adapters() · [src/gpu.rs:908](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L908)

`src_gpu_discover_all_display_adapters` · группа 33

- → calls · read_string() · src/gpu.rs L272
- → calls · format_nvidia_driver_version() · src/gpu.rs L839
- → calls · read_vram_bytes() · src/gpu.rs L805
- → calls · clean() · src/model.rs L73
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · DisplayAdapterSummary · src/gpu.rs L792
- → references · RegStore · src/registry.rs L206

### gpu_menu_title() · [src/gpu.rs:961](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L961)

`src_gpu_gpu_menu_title` · группа 10

- ← calls · run_gpu_menu() · src/gpu.rs L1072
- → references · GpuTarget · src/gpu.rs L36

### select_target() · [src/gpu.rs:973](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L973)

`src_gpu_select_target` · группа 10

- ← calls · apply_gpu_action() · src/gpu.rs L1017
- → references · GpuTarget · src/gpu.rs L36
- → references · GpuVendor · src/gpu.rs L21
- → references · Ui · src/ui.rs L244

### apply_gpu_action() · [src/gpu.rs:1017](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1017)

`src_gpu_apply_gpu_action` · группа 10

- → calls · discover_gpu_targets() · src/gpu.rs L428
- → calls · select_target() · src/gpu.rs L973
- → calls · build_gpu_ops() · src/gpu.rs L478
- ← calls · run_gpu_menu() · src/gpu.rs L1072
- → references · GpuVendor · src/gpu.rs L21
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · apply_with_backup() · src/registry.rs L346
- → ?calls · format_apply_summary() · src/registry.rs L657

### run_gpu_menu() · [src/gpu.rs:1072](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1072)

`src_gpu_run_gpu_menu` · группа 10

- → calls · discover_gpu_targets() · src/gpu.rs L428
- → calls · gpu_menu_title() · src/gpu.rs L961
- → calls · apply_gpu_action() · src/gpu.rs L1017
- ← calls · run() · src/main.rs L182
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244

### seed_gpu() · [src/gpu.rs:1127](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1127)

`src_gpu_seed_gpu` · группа 10

- ← calls · discovers_targets_from_service_enum_and_pci_fallback() · src/gpu.rs L1239
- → references · MockRegistry · src/registry.rs L1097

### nvidia_and_amd_preset_counts_and_sdma_fix() · [src/gpu.rs:1160](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1160)

`src_gpu_nvidia_and_amd_preset_counts_and_sdma_fix` · группа 10

- → calls · build_gpu_ops() · src/gpu.rs L478
- → ?calls · apply_with_backup() · src/registry.rs L346

### driver_versions_do_not_split_unicode_or_accept_non_numeric_suffixes() · [src/gpu.rs:1208](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1208)

`src_gpu_driver_versions_do_not_split_unicode_or_accept_non_numeric_suffixes` · группа 33

- → ?calls · format_nvidia_driver_version() · src/gpu.rs L839

### rejects_invalid_or_guessed_class_keys() · [src/gpu.rs:1219](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1219)

`src_gpu_rejects_invalid_or_guessed_class_keys` · группа 10

- → ?calls · is_valid_gpu_class_subkey() · src/gpu.rs L261
- → ?calls · build_gpu_ops() · src/gpu.rs L478

### discovers_targets_from_service_enum_and_pci_fallback() · [src/gpu.rs:1239](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1239)

`src_gpu_discovers_targets_from_service_enum_and_pci_fallback` · группа 10

- → calls · seed_gpu() · src/gpu.rs L1127
- → calls · discover_gpu_targets() · src/gpu.rs L428

### create_key_false_fails_if_class_key_missing() · [src/gpu.rs:1277](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1277)

`src_gpu_create_key_false_fails_if_class_key_missing` · группа 10

- → calls · build_gpu_ops() · src/gpu.rs L478
- → ?calls · apply_with_backup() · src/registry.rs L346

### gpu_selected_subset_and_live_inspection_work() · [src/gpu.rs:1287](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1287)

`src_gpu_gpu_selected_subset_and_live_inspection_work` · группа 10

- → calls · build_gpu_ops_selected() · src/gpu.rs L744
- → calls · inspect_gpu_adapter() · src/gpu.rs L857
- → ?calls · apply_with_backup() · src/registry.rs L346

### all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback() · [src/gpu.rs:1334](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L1334)

`src_gpu_all_nvidia_and_amd_keys_have_groups_descriptions_and_backup_rollback` · группа 10

- → calls · gpu_entries() · src/gpu.rs L559
- → calls · classify_gpu_key() · src/gpu.rs L567
- → calls · build_gpu_ops_selected() · src/gpu.rs L744
- → calls · restore_backup_file() · src/registry.rs L537
- → ?calls · apply_with_backup() · src/registry.rs L346
- → ?calls · gpu_key_description() · src/gpu.rs L654
- → ?calls · inspect_gpu_adapter() · src/gpu.rs L857
