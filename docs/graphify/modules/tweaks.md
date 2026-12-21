# src/tweaks.rs

Конструкторы операций, исторические наборы и статические тесты. Наличие функции не доказывает возможность её запуска в GUI.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/registry.rs (36), src/journal.rs (13), src/ui.rs (12)

**Входящие явные связи** · src/gui.rs (18), src/profile.rs (13), src/inspector.rs (5), src/studio_pages.rs (3), src/extra_pages.rs (3), src/review_data.rs (1), src/main.rs (1)

**Требуют проверки** · src/llc_parity.rs (18)

## Действия

- Игры · Game Bar · тумблер — Частично
- Игры · Выключить MPO · тумблер — Частично
- Эксперименты · MMCSS · приоритеты звука и сети, тумблер — Частично
- Эксперименты · «Звук заикается» перед тумблером — Частично

## Пройденные тесты этого файла

- ‘tweaks::tests::classify_driver_bytes_distinguishes_netadaptercx_and_ndis’
- ‘tweaks::tests::fso_gamebar_hags_priority_and_clock_presets_match_llc’
- ‘tweaks::tests::llc_v5_mouse_acceleration_and_notifications_presets_match’
- ‘tweaks::tests::mmcss_presets_have_exact_counts_and_values’
- ‘tweaks::tests::mpo_workaround_uses_only_two_existing_display_keys’
- ‘tweaks::tests::services_presets_never_create_keys_and_safe_excludes_risky’
- ‘tweaks::tests::uac_presets_have_exact_counts_and_values’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### tweaks.rs · [src/tweaks.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1)

`src_tweaks` · группа 1


### UAC_KEY · [src/tweaks.rs:17](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L17)

`src_tweaks_uac_key` · группа 1


### GAME_CONFIG_KEY · [src/tweaks.rs:18](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L18)

`src_tweaks_game_config_key` · группа 1


### GAME_DVR_KEY · [src/tweaks.rs:19](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L19)

`src_tweaks_game_dvr_key` · группа 1


### GAME_DVR_POLICY_KEY · [src/tweaks.rs:20](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L20)

`src_tweaks_game_dvr_policy_key` · группа 1


### GAME_BAR_KEY · [src/tweaks.rs:21](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L21)

`src_tweaks_game_bar_key` · группа 1


### HAGS_KEY · [src/tweaks.rs:22](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L22)

`src_tweaks_hags_key` · группа 1


### PRIORITY_CONTROL_KEY · [src/tweaks.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L23)

`src_tweaks_priority_control_key` · группа 1


### KERNEL_SESSION_KEY · [src/tweaks.rs:24](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L24)

`src_tweaks_kernel_session_key` · группа 1


### MMCSS_SERVICE_KEY · [src/tweaks.rs:25](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L25)

`src_tweaks_mmcss_service_key` · группа 1


### MMCSS_PROFILE_KEY · [src/tweaks.rs:26](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L26)

`src_tweaks_mmcss_profile_key` · группа 1


### MMCSS_AUDIO_KEY · [src/tweaks.rs:28](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L28)

`src_tweaks_mmcss_audio_key` · группа 1


### MMCSS_PRO_AUDIO_KEY · [src/tweaks.rs:30](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L30)

`src_tweaks_mmcss_pro_audio_key` · группа 1


### MMCSS_PLAYBACK_KEY · [src/tweaks.rs:32](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L32)

`src_tweaks_mmcss_playback_key` · группа 1


### SAFE_SERVICES · [src/tweaks.rs:34](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L34)

`src_tweaks_safe_services` · группа 12


### LLC_SERVICE_DEFAULTS · [src/tweaks.rs:48](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L48)

`src_tweaks_llc_service_defaults` · группа 12


### uac_disable_ops() · [src/tweaks.rs:70](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L70)

`src_tweaks_uac_disable_ops` · группа 1

- ← calls · run_uac() · src/tweaks.rs L690
- ← calls · uac_presets_have_exact_counts_and_values() · src/tweaks.rs L1180
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40

### uac_enable_ops() · [src/tweaks.rs:88](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L88)

`src_tweaks_uac_enable_ops` · группа 1

- ← calls · run_uac() · src/tweaks.rs L690
- ← calls · uac_presets_have_exact_counts_and_values() · src/tweaks.rs L1180
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40

### mpo_disable_ops() · [src/tweaks.rs:107](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L107)

`src_tweaks_mpo_disable_ops` · группа 1

- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- ← calls · .games() · src/studio_pages.rs L652
- ← calls · mpo_workaround_uses_only_two_existing_display_keys() · src/tweaks.rs L1155
- → references · RegEntrySpec · src/registry.rs L152

### fso_disable_ops() · [src/tweaks.rs:126](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L126)

`src_tweaks_fso_disable_ops` · группа 1

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- ← calls · ops_for_category() · src/profile.rs L631
- ← calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217
- ← calls · run_fso() · src/tweaks.rs L734
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40

### fso_enable_ops() · [src/tweaks.rs:139](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L139)

`src_tweaks_fso_enable_ops` · группа 1

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · run_fso() · src/tweaks.rs L734
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### game_bar_ops() · [src/tweaks.rs:152](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L152)

`src_tweaks_game_bar_ops` · группа 1

- ← calls · game_bar_disable_ops() · src/tweaks.rs L200
- ← calls · game_bar_enable_ops() · src/tweaks.rs L204
- → references · RegEntrySpec · src/registry.rs L152

### game_bar_disable_ops() · [src/tweaks.rs:200](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L200)

`src_tweaks_game_bar_disable_ops` · группа 1

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · ops_for_category() · src/profile.rs L631
- ← calls · snapshot() · src/review_data.rs L3
- ← calls · .games() · src/studio_pages.rs L652
- → calls · game_bar_ops() · src/tweaks.rs L152
- ← calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### game_bar_enable_ops() · [src/tweaks.rs:204](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L204)

`src_tweaks_game_bar_enable_ops` · группа 1

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · .games() · src/studio_pages.rs L652
- → calls · game_bar_ops() · src/tweaks.rs L152
- ← calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### game_mode_ops() · [src/tweaks.rs:208](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L208)

`src_tweaks_game_mode_ops` · группа 1

- ← calls · game_mode_disable_ops() · src/tweaks.rs L221
- ← calls · game_mode_enable_ops() · src/tweaks.rs L225
- → references · RegEntrySpec · src/registry.rs L152

### game_mode_disable_ops() · [src/tweaks.rs:221](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L221)

`src_tweaks_game_mode_disable_ops` · группа 1

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · ops_for_category() · src/profile.rs L631
- → calls · game_mode_ops() · src/tweaks.rs L208
- ← calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### game_mode_enable_ops() · [src/tweaks.rs:225](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L225)

`src_tweaks_game_mode_enable_ops` · группа 1

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- → calls · game_mode_ops() · src/tweaks.rs L208
- ← calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### hags_enable_ops() · [src/tweaks.rs:229](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L229)

`src_tweaks_hags_enable_ops` · группа 1

- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · ops_for_category() · src/profile.rs L631
- ← calls · run_hags() · src/tweaks.rs L868
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### hags_disable_ops() · [src/tweaks.rs:239](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L239)

`src_tweaks_hags_disable_ops` · группа 1

- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · run_hags() · src/tweaks.rs L868
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### win32_priority_separation_ops() · [src/tweaks.rs:249](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L249)

`src_tweaks_win32_priority_separation_ops` · группа 1

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · detects_nvidia_driver_update_and_branch_shift_and_resyncs_to_new_slot() · src/profile.rs L778
- ← calls · reconcile() · src/profile.rs L401
- ← calls · run_win32_priority_separation() · src/tweaks.rs L912
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### clock_interrupts_core0_ops() · [src/tweaks.rs:259](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L259)

`src_tweaks_clock_interrupts_core0_ops` · группа 1

- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · ops_for_category() · src/profile.rs L631
- ← calls · run_clock_interrupts() · src/tweaks.rs L943
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · fso_gamebar_hags_priority_and_clock_presets_match_llc() · src/tweaks.rs L1217

### service_subkey() · [src/tweaks.rs:269](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L269)

`src_tweaks_service_subkey` · группа 1

- ← calls · services_full_disable_ops() · src/tweaks.rs L280
- ← calls · services_presets_never_create_keys_and_safe_excludes_risky() · src/tweaks.rs L1282
- ← calls · services_restore_defaults_ops() · src/tweaks.rs L287
- ← calls · services_safe_disable_ops() · src/tweaks.rs L273

### services_safe_disable_ops() · [src/tweaks.rs:273](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L273)

`src_tweaks_services_safe_disable_ops` · группа 1

- ← calls · .render_services() · src/gui.rs L5627
- ← calls · ops_for_category() · src/profile.rs L631
- ← calls · run_services() · src/tweaks.rs L973
- ← calls · services_presets_never_create_keys_and_safe_excludes_risky() · src/tweaks.rs L1282
- → calls · service_subkey() · src/tweaks.rs L269
- → references · RegEntrySpec · src/registry.rs L152

### services_full_disable_ops() · [src/tweaks.rs:280](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L280)

`src_tweaks_services_full_disable_ops` · группа 1

- ← calls · .render_services() · src/gui.rs L5627
- ← calls · run_services() · src/tweaks.rs L973
- → calls · service_subkey() · src/tweaks.rs L269
- ← calls · services_presets_never_create_keys_and_safe_excludes_risky() · src/tweaks.rs L1282
- → references · RegEntrySpec · src/registry.rs L152

### services_restore_defaults_ops() · [src/tweaks.rs:287](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L287)

`src_tweaks_services_restore_defaults_ops` · группа 1

- ← calls · .render_services() · src/gui.rs L5627
- ← calls · run_services() · src/tweaks.rs L973
- ← calls · services_presets_never_create_keys_and_safe_excludes_risky() · src/tweaks.rs L1282
- → calls · service_subkey() · src/tweaks.rs L269
- → references · RegEntrySpec · src/registry.rs L152

### mmcss_enable_ops() · [src/tweaks.rs:296](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L296)

`src_tweaks_mmcss_enable_ops` · группа 1

- ← calls · .experiments() · src/extra_pages.rs L368
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · mmcss_audio_and_standard_have_separate_match_counts() · src/inspector.rs L1090
- ← calls · run_mmcss() · src/tweaks.rs L1061
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · mmcss_presets_have_exact_counts_and_values() · src/tweaks.rs L1328

### mmcss_disable_ops() · [src/tweaks.rs:306](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L306)

`src_tweaks_mmcss_disable_ops` · группа 1

- ← calls · .experiments() · src/extra_pages.rs L368
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · run_mmcss() · src/tweaks.rs L1061
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · mmcss_presets_have_exact_counts_and_values() · src/tweaks.rs L1328

### mmcss_optimize_ops() · [src/tweaks.rs:316](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L316)

`src_tweaks_mmcss_optimize_ops` · группа 1

- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · mmcss_audio_and_standard_have_separate_match_counts() · src/inspector.rs L1090
- ← calls · ops_for_category() · src/profile.rs L631
- ← calls · run_mmcss() · src/tweaks.rs L1061
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · mmcss_presets_have_exact_counts_and_values() · src/tweaks.rs L1328

### mmcss_fix_audio_stutters_ops() · [src/tweaks.rs:381](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L381)

`src_tweaks_mmcss_fix_audio_stutters_ops` · группа 1

- ← calls · .experiments() · src/extra_pages.rs L368
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- ← calls · mmcss_audio_and_standard_have_separate_match_counts() · src/inspector.rs L1090
- ← calls · audio_profile_restores_only_changed_values_and_refuses_unreadable_targets() · src/profile.rs L951
- ← calls · ops_for_category() · src/profile.rs L631
- ← calls · run_mmcss() · src/tweaks.rs L1061
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40
- ← ?calls · mmcss_presets_have_exact_counts_and_values() · src/tweaks.rs L1328

### mouse_acceleration_disable_ops() · [src/tweaks.rs:410](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L410)

`src_tweaks_mouse_acceleration_disable_ops` · группа 1

- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · ops_for_category() · src/profile.rs L631
- ← calls · llc_v5_mouse_acceleration_and_notifications_presets_match() · src/tweaks.rs L1363
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40

### notifications_disable_ops() · [src/tweaks.rs:421](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L421)

`src_tweaks_notifications_disable_ops` · группа 1

- ← calls · llc_v5_mouse_acceleration_and_notifications_presets_match() · src/tweaks.rs L1363
- → references · RegEntrySpec · src/registry.rs L152
- ← ?calls · compare_windows() · src/llc_parity.rs L40

### status() · [src/tweaks.rs:519](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L519)

`src_tweaks_status` · группа 1

- ← calls · log_and_show_apply() · src/tweaks.rs L546
- ← calls · run_clock_interrupts() · src/tweaks.rs L943
- ← calls · run_fso() · src/tweaks.rs L734
- ← calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- ← calls · run_hags() · src/tweaks.rs L868
- ← calls · run_mmcss() · src/tweaks.rs L1061
- ← calls · run_rollback_menu() · src/tweaks.rs L604
- ← calls · run_services() · src/tweaks.rs L973
- ← calls · run_uac() · src/tweaks.rs L690
- ← calls · run_win32_priority_separation() · src/tweaks.rs L912
- → references · Journal · src/journal.rs L9

### menu_entry() · [src/tweaks.rs:526](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L526)

`src_tweaks_menu_entry` · группа 1

- ← calls · run_rollback_menu() · src/tweaks.rs L604
- → references · Entry · внешний символ
- ← ?calls · run_clock_interrupts() · src/tweaks.rs L943
- ← ?calls · run_fso() · src/tweaks.rs L734
- ← ?calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- ← ?calls · run_hags() · src/tweaks.rs L868
- ← ?calls · run_mmcss() · src/tweaks.rs L1061
- ← ?calls · run_services() · src/tweaks.rs L973
- ← ?calls · run_uac() · src/tweaks.rs L690
- ← ?calls · run_win32_priority_separation() · src/tweaks.rs L912

### log_and_show_apply() · [src/tweaks.rs:546](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L546)

`src_tweaks_log_and_show_apply` · группа 1

- ← calls · apply_and_report() · src/tweaks.rs L572
- → calls · format_apply_summary() · src/registry.rs L657
- → calls · status() · src/tweaks.rs L519
- ← calls · run_services() · src/tweaks.rs L973
- → references · Journal · src/journal.rs L9
- → references · ApplyReport · src/registry.rs L233
- → references · Ui · src/ui.rs L244

### apply_and_report() · [src/tweaks.rs:572](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L572)

`src_tweaks_apply_and_report` · группа 1

- → calls · apply_with_backup() · src/registry.rs L346
- → calls · log_and_show_apply() · src/tweaks.rs L546
- ← calls · run_clock_interrupts() · src/tweaks.rs L943
- ← calls · run_fso() · src/tweaks.rs L734
- ← calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- ← calls · run_hags() · src/tweaks.rs L868
- ← calls · run_mmcss() · src/tweaks.rs L1061
- ← calls · run_uac() · src/tweaks.rs L690
- ← calls · run_win32_priority_separation() · src/tweaks.rs L912
- → references · Journal · src/journal.rs L9
- → references · RegEntrySpec · src/registry.rs L152
- → references · Ui · src/ui.rs L244

### filter_existing_ops() · [src/tweaks.rs:584](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L584)

`src_tweaks_filter_existing_ops` · группа 1

- ← calls · run_services() · src/tweaks.rs L973
- ← calls · services_presets_never_create_keys_and_safe_excludes_risky() · src/tweaks.rs L1282
- → references · RegEntrySpec · src/registry.rs L152
- → references · RegStore · src/registry.rs L206

### format_restore_summary() · [src/tweaks.rs:590](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L590)

`src_tweaks_format_restore_summary` · группа 1

- ← calls · run_rollback_menu() · src/tweaks.rs L604
- → references · RestoreReport · src/registry.rs L249

### run_rollback_menu() · [src/tweaks.rs:604](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L604)

`src_tweaks_run_rollback_menu` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- ← calls · run_fso() · src/tweaks.rs L734
- ← calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- ← calls · run_hags() · src/tweaks.rs L868
- → calls · list_session_backups() · src/registry.rs L646
- → calls · status() · src/tweaks.rs L519
- → calls · menu_entry() · src/tweaks.rs L526
- → calls · restore_backup_file() · src/registry.rs L537
- → calls · format_restore_summary() · src/tweaks.rs L590
- ← calls · run_services() · src/tweaks.rs L973
- ← calls · run_uac() · src/tweaks.rs L690
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244

### run_uac() · [src/tweaks.rs:690](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L690)

`src_tweaks_run_uac` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- → calls · status() · src/tweaks.rs L519
- → calls · apply_and_report() · src/tweaks.rs L572
- → calls · uac_enable_ops() · src/tweaks.rs L88
- → calls · uac_disable_ops() · src/tweaks.rs L70
- → calls · run_rollback_menu() · src/tweaks.rs L604
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · menu_entry() · src/tweaks.rs L526

### run_fso() · [src/tweaks.rs:734](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L734)

`src_tweaks_run_fso` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- → calls · status() · src/tweaks.rs L519
- → calls · apply_and_report() · src/tweaks.rs L572
- → calls · fso_enable_ops() · src/tweaks.rs L139
- → calls · fso_disable_ops() · src/tweaks.rs L126
- → calls · run_rollback_menu() · src/tweaks.rs L604
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · menu_entry() · src/tweaks.rs L526

### run_gamebar_and_gamemode() · [src/tweaks.rs:779](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L779)

`src_tweaks_run_gamebar_and_gamemode` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- → calls · status() · src/tweaks.rs L519
- → calls · apply_and_report() · src/tweaks.rs L572
- → calls · game_bar_disable_ops() · src/tweaks.rs L200
- → calls · game_bar_enable_ops() · src/tweaks.rs L204
- → calls · game_mode_disable_ops() · src/tweaks.rs L221
- → calls · game_mode_enable_ops() · src/tweaks.rs L225
- → calls · run_rollback_menu() · src/tweaks.rs L604
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · menu_entry() · src/tweaks.rs L526

### run_hags() · [src/tweaks.rs:868](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L868)

`src_tweaks_run_hags` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- → calls · status() · src/tweaks.rs L519
- → calls · apply_and_report() · src/tweaks.rs L572
- → calls · hags_enable_ops() · src/tweaks.rs L229
- → calls · hags_disable_ops() · src/tweaks.rs L239
- → calls · run_rollback_menu() · src/tweaks.rs L604
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · menu_entry() · src/tweaks.rs L526

### run_win32_priority_separation() · [src/tweaks.rs:912](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L912)

`src_tweaks_run_win32_priority_separation` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- → calls · status() · src/tweaks.rs L519
- → calls · apply_and_report() · src/tweaks.rs L572
- → calls · win32_priority_separation_ops() · src/tweaks.rs L249
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · menu_entry() · src/tweaks.rs L526

### run_clock_interrupts() · [src/tweaks.rs:943](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L943)

`src_tweaks_run_clock_interrupts` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- → calls · status() · src/tweaks.rs L519
- → calls · apply_and_report() · src/tweaks.rs L572
- → calls · clock_interrupts_core0_ops() · src/tweaks.rs L259
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · menu_entry() · src/tweaks.rs L526

### run_services() · [src/tweaks.rs:973](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L973)

`src_tweaks_run_services` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- → calls · status() · src/tweaks.rs L519
- → calls · services_safe_disable_ops() · src/tweaks.rs L273
- → calls · services_full_disable_ops() · src/tweaks.rs L280
- → calls · services_restore_defaults_ops() · src/tweaks.rs L287
- → calls · run_rollback_menu() · src/tweaks.rs L604
- → calls · filter_existing_ops() · src/tweaks.rs L584
- → calls · apply_with_backup() · src/registry.rs L346
- → calls · log_and_show_apply() · src/tweaks.rs L546
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · menu_entry() · src/tweaks.rs L526

### run_mmcss() · [src/tweaks.rs:1061](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1061)

`src_tweaks_run_mmcss` · группа 1

- ← calls · handle_route() · src/tweaks.rs L1133
- → calls · status() · src/tweaks.rs L519
- → calls · apply_and_report() · src/tweaks.rs L572
- → calls · mmcss_enable_ops() · src/tweaks.rs L296
- → calls · mmcss_disable_ops() · src/tweaks.rs L306
- → calls · mmcss_optimize_ops() · src/tweaks.rs L316
- → calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244
- → ?calls · menu_entry() · src/tweaks.rs L526

### handle_route() · [src/tweaks.rs:1133](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1133)

`src_tweaks_handle_route` · группа 1

- ← calls · run() · src/main.rs L182
- → calls · run_uac() · src/tweaks.rs L690
- → calls · run_fso() · src/tweaks.rs L734
- → calls · run_gamebar_and_gamemode() · src/tweaks.rs L779
- → calls · run_hags() · src/tweaks.rs L868
- → calls · run_win32_priority_separation() · src/tweaks.rs L912
- → calls · run_clock_interrupts() · src/tweaks.rs L943
- → calls · run_services() · src/tweaks.rs L973
- → calls · run_mmcss() · src/tweaks.rs L1061
- → calls · run_rollback_menu() · src/tweaks.rs L604
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244

### mpo_workaround_uses_only_two_existing_display_keys() · [src/tweaks.rs:1155](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1155)

`src_tweaks_mpo_workaround_uses_only_two_existing_display_keys` · группа 1

- → calls · mpo_disable_ops() · src/tweaks.rs L107
- → calls · apply_with_backup() · src/registry.rs L346

### uac_presets_have_exact_counts_and_values() · [src/tweaks.rs:1180](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1180)

`src_tweaks_uac_presets_have_exact_counts_and_values` · группа 1

- → calls · uac_disable_ops() · src/tweaks.rs L70
- → calls · uac_enable_ops() · src/tweaks.rs L88

### fso_gamebar_hags_priority_and_clock_presets_match_llc() · [src/tweaks.rs:1217](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1217)

`src_tweaks_fso_gamebar_hags_priority_and_clock_presets_match_llc` · группа 1

- → calls · fso_disable_ops() · src/tweaks.rs L126
- → ?calls · fso_enable_ops() · src/tweaks.rs L139
- → ?calls · game_bar_disable_ops() · src/tweaks.rs L200
- → ?calls · game_bar_enable_ops() · src/tweaks.rs L204
- → ?calls · game_mode_disable_ops() · src/tweaks.rs L221
- → ?calls · game_mode_enable_ops() · src/tweaks.rs L225
- → ?calls · hags_enable_ops() · src/tweaks.rs L229
- → ?calls · hags_disable_ops() · src/tweaks.rs L239
- → ?calls · win32_priority_separation_ops() · src/tweaks.rs L249
- → ?calls · clock_interrupts_core0_ops() · src/tweaks.rs L259

### services_presets_never_create_keys_and_safe_excludes_risky() · [src/tweaks.rs:1282](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1282)

`src_tweaks_services_presets_never_create_keys_and_safe_excludes_risky` · группа 1

- → calls · services_safe_disable_ops() · src/tweaks.rs L273
- → calls · services_full_disable_ops() · src/tweaks.rs L280
- → calls · services_restore_defaults_ops() · src/tweaks.rs L287
- → calls · service_subkey() · src/tweaks.rs L269
- → calls · filter_existing_ops() · src/tweaks.rs L584

### mmcss_presets_have_exact_counts_and_values() · [src/tweaks.rs:1328](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1328)

`src_tweaks_mmcss_presets_have_exact_counts_and_values` · группа 1

- → ?calls · mmcss_enable_ops() · src/tweaks.rs L296
- → ?calls · mmcss_disable_ops() · src/tweaks.rs L306
- → ?calls · mmcss_optimize_ops() · src/tweaks.rs L316
- → ?calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381

### classify_driver_bytes_distinguishes_netadaptercx_and_ndis() · [src/tweaks.rs:1343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1343)

`src_tweaks_classify_driver_bytes_distinguishes_netadaptercx_and_ndis` · группа 1


### llc_v5_mouse_acceleration_and_notifications_presets_match() · [src/tweaks.rs:1363](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L1363)

`src_tweaks_llc_v5_mouse_acceleration_and_notifications_presets_match` · группа 1

- → calls · mouse_acceleration_disable_ops() · src/tweaks.rs L410
- → calls · notifications_disable_ops() · src/tweaks.rs L421
- → calls · apply_with_backup() · src/registry.rs L346
