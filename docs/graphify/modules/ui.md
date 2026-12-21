# src/ui.rs

Текстовый интерфейс и проверки вёрстки терминала. Визуальный Windows-интерфейс находится в gui.rs.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/model.rs (6)

**Входящие явные связи** · src/tweaks.rs (12), src/power_manager.rs (4), src/gpu.rs (3), src/network.rs (2), src/power.rs (1)

**Требуют проверки** · src/gui.rs (42), src/studio_pages.rs (14), src/extra_pages.rs (5)

## Пройденные тесты этого файла

- ‘ui::tests::answer_stays_visible_with_a_long_prompt_and_unicode’
- ‘ui::tests::compact_menu_shows_last_action_and_search_hint’
- ‘ui::tests::f1_view_renders_long_registry_paths_and_unicode’
- ‘ui::tests::search_keeps_action_ids_and_matches_russian_or_original_labels’
- ‘ui::tests::tiny_and_large_frames_render_without_overflow_or_changes’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### ui.rs · [src/ui.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L1)

`src_ui` · группа 11


### BG · [src/ui.rs:19](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L19)

`src_ui_bg` · группа 11

- → references · Color · внешний символ

### PANEL · [src/ui.rs:20](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L20)

`src_ui_panel` · группа 11

- → references · Color · внешний символ

### MINT · [src/ui.rs:21](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L21)

`src_ui_mint` · группа 11

- → references · Color · внешний символ

### TEXT · [src/ui.rs:22](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L22)

`src_ui_text` · группа 11

- → references · Color · внешний символ

### MUTED · [src/ui.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L23)

`src_ui_muted` · группа 11

- → references · Color · внешний символ

### block() · [src/ui.rs:24](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L24)

`src_ui_block` · группа 41

- ← calls · frame() · src/ui.rs L75
- ← calls · input_frame() · src/ui.rs L203

### BodyMode · [src/ui.rs:33](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L33)

`src_ui_bodymode` · группа 25

- ← references · frame() · src/ui.rs L75
- → case_of · Text · src/ui.rs L34
- → case_of · Input · src/ui.rs L35

### Text · [src/ui.rs:34](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L34)

`src_ui_bodymode_text` · группа 25

- ← case_of · BodyMode · src/ui.rs L33

### Input · [src/ui.rs:35](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L35)

`src_ui_bodymode_input` · группа 25

- ← case_of · BodyMode · src/ui.rs L33

### screen_areas() · [src/ui.rs:38](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L38)

`src_ui_screen_areas` · группа 41

- ← calls · frame() · src/ui.rs L75
- ← calls · input_frame() · src/ui.rs L203
- → references · Rect · внешний символ

### MenuView · [src/ui.rs:51](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L51)

`src_ui_menuview` · группа 25

- → references · Entry · внешний символ
- ← references · frame() · src/ui.rs L75

### matching_entries() · [src/ui.rs:57](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L57)

`src_ui_matching_entries` · группа 25

- → calls · label() · src/model.rs L78
- ← calls · search_keeps_action_ids_and_matches_russian_or_original_labels() · src/ui.rs L457
- ← calls · .choose_at() · src/ui.rs L270
- → references · Entry · внешний символ

### frame() · [src/ui.rs:75](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L75)

`src_ui_frame` · группа 25

- ← calls · compact_menu_shows_last_action_and_search_hint() · src/ui.rs L473
- ← calls · f1_view_renders_long_registry_paths_and_unicode() · src/ui.rs L513
- → calls · clean() · src/model.rs L73
- → calls · block() · src/ui.rs L24
- → calls · label() · src/model.rs L78
- → calls · screen_areas() · src/ui.rs L38
- ← calls · input_frame() · src/ui.rs L203
- ← calls · snapshot() · src/ui.rs L423
- ← calls · .choose_at() · src/ui.rs L270
- ← calls · .text() · src/ui.rs L356
- → references · BodyMode · src/ui.rs L33
- → references · MenuView · src/ui.rs L51
- ← ?calls · symbol() · src/studio_pages.rs L23

### input_frame() · [src/ui.rs:203](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L203)

`src_ui_input_frame` · группа 41

- ← calls · answer_stays_visible_with_a_long_prompt_and_unicode() · src/ui.rs L529
- → calls · frame() · src/ui.rs L75
- → calls · screen_areas() · src/ui.rs L38
- → calls · clean() · src/model.rs L73
- → calls · block() · src/ui.rs L24
- ← calls · .input() · src/ui.rs L389

### ScreenGuard · [src/ui.rs:237](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L237)

`src_ui_screenguard` · группа 49

- ← references · Ui · src/ui.rs L244
- → method · .drop() · src/ui.rs L239

### .drop() · [src/ui.rs:239](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L239)

`src_ui_screenguard_drop` · группа 49

- ← method · ScreenGuard · src/ui.rs L237

### Ui · [src/ui.rs:244](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L244)

`src_ui_ui` · группа 8

- → references · Terminal · внешний символ
- → references · ScreenGuard · src/ui.rs L237
- → references · CrosstermBackend · внешний символ
- → references · Stdout · внешний символ
- ← references · apply_gpu_action() · src/gpu.rs L1017
- ← references · run_gpu_menu() · src/gpu.rs L1072
- ← references · select_target() · src/gpu.rs L973
- ← references · apply_network_mode() · src/network.rs L623
- ← references · run_network_menu() · src/network.rs L679
- ← references · browse_subgroups_and_settings() · src/power_manager.rs L1162
- ← references · edit_single_setting() · src/power_manager.rs L1064
- ← references · run_power_manager_menu() · src/power_manager.rs L1442
- ← references · run_quick_toggles() · src/power_manager.rs L1277
- ← references · run_power_menu() · src/power.rs L462
- ← references · apply_and_report() · src/tweaks.rs L572
- ← references · handle_route() · src/tweaks.rs L1133
- ← references · log_and_show_apply() · src/tweaks.rs L546
- ← references · run_clock_interrupts() · src/tweaks.rs L943
- ← references · run_fso() · src/tweaks.rs L734
- ← references · run_gamebar_and_gamemode() · src/tweaks.rs L779
- ← references · run_hags() · src/tweaks.rs L868
- ← references · run_mmcss() · src/tweaks.rs L1061
- ← references · run_rollback_menu() · src/tweaks.rs L604
- ← references · run_services() · src/tweaks.rs L973
- ← references · run_uac() · src/tweaks.rs L690
- ← references · run_win32_priority_separation() · src/tweaks.rs L912
- → method · .new() · src/ui.rs L249
- → method · .choose() · src/ui.rs L262
- → method · .choose_at() · src/ui.rs L270
- → method · .text() · src/ui.rs L356
- → method · .input() · src/ui.rs L389
- ← ?references · .experiments() · src/extra_pages.rs L368
- ← ?references · .home() · src/extra_pages.rs L99
- ← ?references · .maintenance() · src/extra_pages.rs L318
- ← ?references · .plan_details() · src/extra_pages.rs L4
- ← ?references · .system_page() · src/extra_pages.rs L191
- ← ?references · accent_card() · src/gui.rs L6368
- ← ?references · ambience() · src/gui.rs L6414
- ← ?references · draw_exovance_emblem() · src/gui.rs L5959
- ← ?references · draw_hw_icon() · src/gui.rs L5994
- ← ?references · draw_nav_icon() · src/gui.rs L6088
- ← ?references · draw_progress_ring() · src/gui.rs L6191
- ← ?references · draw_ribbon() · src/gui.rs L6444
- ← ?references · .registry_action() · src/gui.rs L4159
- ← ?references · .registry_details() · src/gui.rs L4179
- ← ?references · .registry_rows() · src/gui.rs L4197
- ← ?references · .render_bottom_console() · src/gui.rs L2531
- ← ?references · .render_clock_and_audio() · src/gui.rs L4204
- ← ?references · .render_dashboard() · src/gui.rs L2679
- ← ?references · .render_gpu_studio() · src/gui.rs L3501
- ← ?references · .render_gpu_table() · src/gui.rs L3846
- ← ?references · .render_matrix_row() · src/gui.rs L3451
- ← ?references · .render_network() · src/gui.rs L5353
- ← ?references · .render_power() · src/gui.rs L4429
- ← ?references · .render_power_diff_tab() · src/gui.rs L4735
- ← ?references · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← ?references · .render_recovery() · src/gui.rs L5791
- ← ?references · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← ?references · .render_services() · src/gui.rs L5627
- ← ?references · .render_sidebar() · src/gui.rs L2414
- ← ?references · .render_subsystems_card() · src/gui.rs L3332
- ← ?references · .render_toast() · src/gui.rs L2580
- ← ?references · .render_tweak_card() · src/gui.rs L4356
- ← ?references · .render_windows_kernel() · src/gui.rs L4058
- ← ?references · .startup_card() · src/gui.rs L2599
- ← ?references · .title_bar() · src/gui.rs L2368
- ← ?references · net_metric_card() · src/gui.rs L6649
- ← ?references · origin_badge() · src/gui.rs L6640
- ← ?references · overview_tile() · src/gui.rs L6319
- ← ?references · pill_badge() · src/gui.rs L6611
- ← ?references · progress_bar() · src/gui.rs L6676
- ← ?references · render_audit_mini_table() · src/gui.rs L6706
- ← ?references · render_diff_badge() · src/gui.rs L6689
- ← ?references · render_driver_column() · src/gui.rs L6220
- ← ?references · render_power_value_editor() · src/gui.rs L6772
- ← ?references · responsive_columns() · src/gui.rs L6272
- ← ?references · section_header() · src/gui.rs L6531
- ← ?references · short_line() · src/gui.rs L6304
- ← ?references · action() · src/studio_pages.rs L254
- ← ?references · .games() · src/studio_pages.rs L652
- ← ?references · .hardware() · src/studio_pages.rs L336
- ← ?references · .health_rows() · src/studio_pages.rs L918
- ← ?references · .link_row() · src/studio_pages.rs L314
- ← ?references · .look() · src/studio_pages.rs L840
- ← ?references · .quick_tool() · src/studio_pages.rs L330
- ← ?references · group() · src/studio_pages.rs L183
- ← ?references · heading() · src/studio_pages.rs L195
- ← ?references · nav_symbol() · src/studio_pages.rs L171
- ← ?references · row() · src/studio_pages.rs L205
- ← ?references · switch() · src/studio_pages.rs L271
- ← ?references · symbol() · src/studio_pages.rs L23

### .new() · [src/ui.rs:249](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L249)

`src_ui_ui_new` · группа 8

- ← method · Ui · src/ui.rs L244

### .choose() · [src/ui.rs:262](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L262)

`src_ui_ui_choose` · группа 25

- → calls · .choose_at() · src/ui.rs L270
- → references · Entry · внешний символ
- ← method · Ui · src/ui.rs L244

### .choose_at() · [src/ui.rs:270](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L270)

`src_ui_ui_choose_at` · группа 25

- ← calls · .choose() · src/ui.rs L262
- → calls · frame() · src/ui.rs L75
- → calls · matching_entries() · src/ui.rs L57
- → calls · .text() · src/ui.rs L356
- → references · Entry · внешний символ
- ← method · Ui · src/ui.rs L244

### .text() · [src/ui.rs:356](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L356)

`src_ui_ui_text` · группа 25

- ← calls · .choose_at() · src/ui.rs L270
- → calls · frame() · src/ui.rs L75
- ← method · Ui · src/ui.rs L244

### .input() · [src/ui.rs:389](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L389)

`src_ui_ui_input` · группа 41

- → calls · input_frame() · src/ui.rs L203
- ← method · Ui · src/ui.rs L244

### snapshot() · [src/ui.rs:423](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L423)

`src_ui_snapshot` · группа 25

- → calls · catalog() · src/model.rs L69
- → calls · frame() · src/ui.rs L75
- ← calls · tiny_and_large_frames_render_without_overflow_or_changes() · src/ui.rs L505

### search_keeps_action_ids_and_matches_russian_or_original_labels() · [src/ui.rs:457](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L457)

`src_ui_search_keeps_action_ids_and_matches_russian_or_original_labels` · группа 25

- → calls · catalog() · src/model.rs L69
- → calls · matching_entries() · src/ui.rs L57

### compact_menu_shows_last_action_and_search_hint() · [src/ui.rs:473](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L473)

`src_ui_compact_menu_shows_last_action_and_search_hint` · группа 25

- → calls · frame() · src/ui.rs L75

### tiny_and_large_frames_render_without_overflow_or_changes() · [src/ui.rs:505](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L505)

`src_ui_tiny_and_large_frames_render_without_overflow_or_changes` · группа 25

- → calls · snapshot() · src/ui.rs L423

### f1_view_renders_long_registry_paths_and_unicode() · [src/ui.rs:513](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L513)

`src_ui_f1_view_renders_long_registry_paths_and_unicode` · группа 25

- → calls · frame() · src/ui.rs L75

### answer_stays_visible_with_a_long_prompt_and_unicode() · [src/ui.rs:529](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/ui.rs#L529)

`src_ui_answer_stays_visible_with_a_long_prompt_and_unicode` · группа 41

- → calls · input_frame() · src/ui.rs L203
