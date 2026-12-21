# src/network.rs

Поиск Ethernet, NDIS и NetAdapterCx, поддержка moderation, построение команд для выбранной карты.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/registry.rs (9), src/journal.rs (2), src/ui.rs (2), src/model.rs (1)

**Входящие явные связи** · src/profile.rs (10), src/inspector.rs (6), src/gui.rs (5), src/llc_parity.rs (2), src/extra_pages.rs (1), src/diagnostics.rs (1), src/main.rs (1)

**Требуют проверки** · src/registry.rs (4), src/gui.rs (2)

## Действия

- Железо · Сеть — Studio
- Игры · Выключить модерацию прерываний · тумблер — Реализовано

## Пройденные тесты этого файла

- ‘network::tests::detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths’
- ‘network::tests::discovers_only_physical_wired_ethernet_adapters’
- ‘network::tests::llc_keeps_rsc_and_uso_enabled_and_power_changes_separate’
- ‘network::tests::missing_and_ambiguous_driver_evidence_stays_unknown’
- ‘network::tests::power_saving_values_match_both_cmd_menus’
- ‘network::tests::realtek_moderation_requires_driver_support_and_rechecks_after_reload’
- ‘network::tests::unspecified_media_alone_does_not_identify_ethernet’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### network.rs · [src/network.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L1)

`src_network` · группа 0


### NET_CLASS_KEY · [src/network.rs:18](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L18)

`src_network_net_class_key` · группа 0


### NDIS_PARAMS_KEY · [src/network.rs:20](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L20)

`src_network_ndis_params_key` · группа 0


### NCF_VIRTUAL · [src/network.rs:22](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L22)

`src_network_ncf_virtual` · группа 0


### NCF_PHYSICAL · [src/network.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L23)

`src_network_ncf_physical` · группа 0


### IF_TYPE_ETHERNET_CSMACD · [src/network.rs:24](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L24)

`src_network_if_type_ethernet_csmacd` · группа 0


### MEDIA_UNSPECIFIED · [src/network.rs:25](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L25)

`src_network_media_unspecified` · группа 0


### MEDIA_802_3 · [src/network.rs:26](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L26)

`src_network_media_802_3` · группа 0


### BINARY_SCAN_LIMIT · [src/network.rs:27](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L27)

`src_network_binary_scan_limit` · группа 0


### DriverStack · [src/network.rs:30](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L30)

`src_network_driverstack` · группа 0

- ← references · NetworkAdapter · src/network.rs L70
- ← references · detect_driver_stack_from_bytes() · src/network.rs L314
- ← references · detect_driver_stack_from_file() · src/network.rs L330
- → case_of · Unknown · src/network.rs L31
- → case_of · Ndis · src/network.rs L32
- → case_of · NetAdapterCx · src/network.rs L33
- → method · .label() · src/network.rs L37
- ← ?references · stack_hint() · src/gui.rs L6292

### Unknown · [src/network.rs:31](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L31)

`src_network_driverstack_unknown` · группа 0

- ← case_of · DriverStack · src/network.rs L30

### Ndis · [src/network.rs:32](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L32)

`src_network_driverstack_ndis` · группа 0

- ← case_of · DriverStack · src/network.rs L30

### NetAdapterCx · [src/network.rs:33](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L33)

`src_network_driverstack_netadaptercx` · группа 0

- ← case_of · DriverStack · src/network.rs L30

### .label() · [src/network.rs:37](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L37)

`src_network_driverstack_label` · группа 0

- ← method · DriverStack · src/network.rs L30

### NetworkMode · [src/network.rs:47](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L47)

`src_network_networkmode` · группа 0

- ← references · ExovanceGuiApp · src/gui.rs L266
- ← references · WorkerCommand · src/gui.rs L145
- ← references · parse_network_mode() · src/profile.rs L188
- ← references · apply_network_mode() · src/network.rs L623
- ← references · build_network_ops() · src/network.rs L532
- ← references · moderation_change_is_valid() · src/network.rs L491
- → case_of · ModerationOff · src/network.rs L49
- → case_of · ModerationOn · src/network.rs L51
- → case_of · OriginalLlc · src/network.rs L52
- → case_of · PowersavingOff · src/network.rs L53
- → case_of · Revert · src/network.rs L54
- → method · .title() · src/network.rs L58

### ModerationOff · [src/network.rs:49](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L49)

`src_network_networkmode_moderationoff` · группа 0

- ← case_of · NetworkMode · src/network.rs L47

### ModerationOn · [src/network.rs:51](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L51)

`src_network_networkmode_moderationon` · группа 0

- ← case_of · NetworkMode · src/network.rs L47

### OriginalLlc · [src/network.rs:52](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L52)

`src_network_networkmode_originalllc` · группа 0

- ← case_of · NetworkMode · src/network.rs L47

### PowersavingOff · [src/network.rs:53](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L53)

`src_network_networkmode_powersavingoff` · группа 0

- ← case_of · NetworkMode · src/network.rs L47

### Revert · [src/network.rs:54](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L54)

`src_network_networkmode_revert` · группа 0

- ← case_of · NetworkMode · src/network.rs L47

### .title() · [src/network.rs:58](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L58)

`src_network_networkmode_title` · группа 0

- ← calls · apply_network_mode() · src/network.rs L623
- ← method · NetworkMode · src/network.rs L47

### NetworkAdapter · [src/network.rs:70](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L70)

`src_network_networkadapter` · группа 0

- ← references · NetworkAdapterAudit · src/inspector.rs L186
- → references · DriverStack · src/network.rs L30
- ← references · discover_wired_adapters() · src/network.rs L363
- ← references · apply_network_mode() · src/network.rs L623
- ← references · build_network_ops() · src/network.rs L532
- ← references · format_adapter_overview() · src/network.rs L608
- ← references · moderation_change_is_valid() · src/network.rs L491
- ← references · moderation_state_with_store() · src/network.rs L457
- ← ?references · WorkerCommand · src/gui.rs L145

### POWERSAVING_STRINGS · [src/network.rs:89](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L89)

`src_network_powersaving_strings` · группа 0


### POWERSAVING_DWORDS · [src/network.rs:152](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L152)

`src_network_powersaving_dwords` · группа 0


### ORIGINAL_LLC_ADAPTER_STRINGS · [src/network.rs:158](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L158)

`src_network_original_llc_adapter_strings` · группа 0


### NDIS_PARAMETER_DWORDS · [src/network.rs:218](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L218)

`src_network_ndis_parameter_dwords` · группа 0


### read_string() · [src/network.rs:228](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L228)

`src_network_read_string` · группа 0

- ← calls · discover_wired_adapters() · src/network.rs L363
- ← calls · moderation_state_with_store() · src/network.rs L457
- → references · RegStore · src/registry.rs L206

### read_u32_flex() · [src/network.rs:242](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L242)

`src_network_read_u32_flex` · группа 0

- ← calls · discover_wired_adapters() · src/network.rs L363
- → references · RegStore · src/registry.rs L206

### is_four_digit_subkey() · [src/network.rs:260](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L260)

`src_network_is_four_digit_subkey` · группа 0

- ← calls · discover_wired_adapters() · src/network.rs L363
- ← calls · moderation_state_with_store() · src/network.rs L457

### resolve_driver_image_path() · [src/network.rs:265](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L265)

`src_network_resolve_driver_image_path` · группа 0

- ← calls · detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths() · src/network.rs L1021
- ← calls · discover_wired_adapters() · src/network.rs L363

### detect_driver_stack_from_bytes() · [src/network.rs:314](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L314)

`src_network_detect_driver_stack_from_bytes` · группа 0

- ← calls · detect_driver_stack_from_file() · src/network.rs L330
- → references · DriverStack · src/network.rs L30
- ← ?calls · detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths() · src/network.rs L1021
- ← ?calls · missing_and_ambiguous_driver_evidence_stays_unknown() · src/network.rs L1005

### detect_driver_stack_from_file() · [src/network.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L330)

`src_network_detect_driver_stack_from_file` · группа 0

- → calls · detect_driver_stack_from_bytes() · src/network.rs L314
- ← calls · discover_wired_adapters() · src/network.rs L363
- → references · DriverStack · src/network.rs L30
- ← ?calls · missing_and_ambiguous_driver_evidence_stays_unknown() · src/network.rs L1005

### is_wired_ethernet_adapter() · [src/network.rs:345](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L345)

`src_network_is_wired_ethernet_adapter` · группа 0

- ← calls · discover_wired_adapters() · src/network.rs L363
- ← ?calls · unspecified_media_alone_does_not_identify_ethernet() · src/network.rs L942

### discover_wired_adapters() · [src/network.rs:363](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L363)

`src_network_discover_wired_adapters` · группа 0

- ← calls · collect_with_store() · src/diagnostics.rs L200
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- ← calls · dashboard_counts_shared_keys_once_and_uses_llc() · src/inspector.rs L1062
- ← calls · compare_devices() · src/llc_parity.rs L108
- ← calls · apply_network_mode() · src/network.rs L623
- → calls · is_four_digit_subkey() · src/network.rs L260
- → calls · read_u32_flex() · src/network.rs L242
- → calls · is_wired_ethernet_adapter() · src/network.rs L345
- → calls · read_string() · src/network.rs L228
- → calls · resolve_driver_image_path() · src/network.rs L265
- → calls · detect_driver_stack_from_file() · src/network.rs L330
- → calls · clean() · src/model.rs L73
- ← calls · discovers_only_physical_wired_ethernet_adapters() · src/network.rs L956
- ← calls · llc_keeps_rsc_and_uso_enabled_and_power_changes_separate() · src/network.rs L1054
- ← calls · realtek_moderation_requires_driver_support_and_rechecks_after_reload() · src/network.rs L817
- ← calls · run_network_menu() · src/network.rs L679
- ← calls · exact_llc_mode_is_preserved_when_power_saving_is_off() · src/profile.rs L861
- ← calls · retired_esports_profile_cannot_change_network_settings() · src/profile.rs L908
- ← calls · same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() · src/profile.rs L876
- ← calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- → references · NetworkAdapter · src/network.rs L70
- → references · RegStore · src/registry.rs L206

### INTERRUPT_MODERATION · [src/network.rs:450](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L450)

`src_network_interrupt_moderation` · группа 0


### moderation_state_with_store() · [src/network.rs:457](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L457)

`src_network_moderation_state_with_store` · группа 0

- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · is_four_digit_subkey() · src/network.rs L260
- → calls · read_string() · src/network.rs L228
- → references · NetworkAdapter · src/network.rs L70
- → references · RegStore · src/registry.rs L206
- ← ?calls · realtek_moderation_requires_driver_support_and_rechecks_after_reload() · src/network.rs L817

### moderation_change_is_valid() · [src/network.rs:491](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L491)

`src_network_moderation_change_is_valid` · группа 0

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · apply_network_mode() · src/network.rs L623
- → references · NetworkAdapter · src/network.rs L70
- → references · NetworkMode · src/network.rs L47
- → references · RegStore · src/registry.rs L206
- ← ?calls · realtek_moderation_requires_driver_support_and_rechecks_after_reload() · src/network.rs L817

### push_powersaving_ops() · [src/network.rs:504](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L504)

`src_network_push_powersaving_ops` · группа 0

- ← calls · build_network_ops() · src/network.rs L532
- → references · RegEntrySpec · src/registry.rs L152

### push_ndis_ops() · [src/network.rs:519](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L519)

`src_network_push_ndis_ops` · группа 0

- ← calls · build_network_ops() · src/network.rs L532
- → references · RegEntrySpec · src/registry.rs L152

### build_network_ops() · [src/network.rs:532](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L532)

`src_network_build_network_ops` · группа 0

- ← calls · .plan_details() · src/extra_pages.rs L4
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- ← calls · dashboard_counts_shared_keys_once_and_uses_llc() · src/inspector.rs L1062
- ← calls · compare_devices() · src/llc_parity.rs L108
- ← calls · apply_network_mode() · src/network.rs L623
- → calls · push_ndis_ops() · src/network.rs L519
- → calls · push_powersaving_ops() · src/network.rs L504
- ← calls · llc_keeps_rsc_and_uso_enabled_and_power_changes_separate() · src/network.rs L1054
- ← calls · realtek_moderation_requires_driver_support_and_rechecks_after_reload() · src/network.rs L817
- ← calls · exact_llc_mode_is_preserved_when_power_saving_is_off() · src/profile.rs L861
- ← calls · reconcile() · src/profile.rs L401
- ← calls · retired_esports_profile_cannot_change_network_settings() · src/profile.rs L908
- ← calls · same_model_nics_are_bound_by_instance_and_global_ndis_is_written_once() · src/profile.rs L876
- ← calls · v1_profiles_keep_system_targets_but_never_guess_device_ids() · src/profile.rs L921
- → references · RegEntrySpec · src/registry.rs L152
- → references · NetworkAdapter · src/network.rs L70
- → references · NetworkMode · src/network.rs L47

### format_adapter_overview() · [src/network.rs:608](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L608)

`src_network_format_adapter_overview` · группа 0

- → references · NetworkAdapter · src/network.rs L70
- ← ?calls · run_network_menu() · src/network.rs L679

### apply_network_mode() · [src/network.rs:623](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L623)

`src_network_apply_network_mode` · группа 0

- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → calls · moderation_change_is_valid() · src/network.rs L491
- → calls · .title() · src/network.rs L58
- ← calls · run_network_menu() · src/network.rs L679
- → references · Journal · src/journal.rs L9
- → references · NetworkAdapter · src/network.rs L70
- → references · NetworkMode · src/network.rs L47
- → references · Ui · src/ui.rs L244
- → ?calls · apply_with_backup() · src/registry.rs L346
- → ?calls · format_apply_summary() · src/registry.rs L657

### run_network_menu() · [src/network.rs:679](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L679)

`src_network_run_network_menu` · группа 0

- ← calls · run() · src/main.rs L182
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · apply_network_mode() · src/network.rs L623
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · format_adapter_overview() · src/network.rs L608

### seed_adapter() · [src/network.rs:779](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L779)

`src_network_seed_adapter` · группа 0

- ← calls · discovers_only_physical_wired_ethernet_adapters() · src/network.rs L956
- ← calls · llc_keeps_rsc_and_uso_enabled_and_power_changes_separate() · src/network.rs L1054
- ← calls · realtek_moderation_requires_driver_support_and_rechecks_after_reload() · src/network.rs L817
- → references · MockRegistry · src/registry.rs L1097

### realtek_moderation_requires_driver_support_and_rechecks_after_reload() · [src/network.rs:817](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L817)

`src_network_realtek_moderation_requires_driver_support_and_rechecks_after_reload` · группа 0

- → calls · seed_adapter() · src/network.rs L779
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → ?calls · apply_with_backup() · src/registry.rs L346
- → ?calls · moderation_change_is_valid() · src/network.rs L491
- → ?calls · moderation_state_with_store() · src/network.rs L457

### power_saving_values_match_both_cmd_menus() · [src/network.rs:909](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L909)

`src_network_power_saving_values_match_both_cmd_menus` · группа 0


### unspecified_media_alone_does_not_identify_ethernet() · [src/network.rs:942](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L942)

`src_network_unspecified_media_alone_does_not_identify_ethernet` · группа 0

- → ?calls · is_wired_ethernet_adapter() · src/network.rs L345

### discovers_only_physical_wired_ethernet_adapters() · [src/network.rs:956](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L956)

`src_network_discovers_only_physical_wired_ethernet_adapters` · группа 0

- → calls · seed_adapter() · src/network.rs L779
- → calls · discover_wired_adapters() · src/network.rs L363

### missing_and_ambiguous_driver_evidence_stays_unknown() · [src/network.rs:1005](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L1005)

`src_network_missing_and_ambiguous_driver_evidence_stays_unknown` · группа 0

- → ?calls · detect_driver_stack_from_file() · src/network.rs L330
- → ?calls · detect_driver_stack_from_bytes() · src/network.rs L314

### detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths() · [src/network.rs:1021](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L1021)

`src_network_detects_ndis_vs_netadaptercx_from_binary_bytes_and_paths` · группа 0

- → calls · resolve_driver_image_path() · src/network.rs L265
- → ?calls · detect_driver_stack_from_bytes() · src/network.rs L314

### llc_keeps_rsc_and_uso_enabled_and_power_changes_separate() · [src/network.rs:1054](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L1054)

`src_network_llc_keeps_rsc_and_uso_enabled_and_power_changes_separate` · группа 0

- → calls · seed_adapter() · src/network.rs L779
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → ?calls · apply_with_backup() · src/registry.rs L346
