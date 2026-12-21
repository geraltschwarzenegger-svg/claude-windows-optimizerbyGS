# src/model.rs

Типы и каталог текстового меню, фильтрация строк.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Входящие явные связи** · src/ui.rs (6), src/backend.rs (2), src/gpu.rs (2), src/journal.rs (2), src/power_manager.rs (2), src/main.rs (1), src/inspector.rs (1), src/network.rs (1), src/power.rs (1)

## Пройденные тесты этого файла

- ‘model::tests::all_legacy_sections_have_help_and_unique_routes’
- ‘model::tests::device_text_cannot_inject_terminal_escape_sequences’
- ‘model::tests::empty_menu_and_headers_are_not_actions’
- ‘model::tests::selection_skips_headers_and_wraps’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### model.rs · [src/model.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L1)

`src_model` · группа 22


### Help · [src/model.rs:6](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L6)

`src_model_help` · группа 22

- ← references · Entry · src/model.rs L28
- → method · .lines() · src/model.rs L15

### .lines() · [src/model.rs:15](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L15)

`src_model_help_lines` · группа 22

- ← method · Help · src/model.rs L6

### Entry · [src/model.rs:28](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L28)

`src_model_entry` · группа 22

- → references · Value · внешний символ
- → references · Help · src/model.rs L6
- ← references · catalog() · src/model.rs L69
- ← references · Request · src/model.rs L52
- ← references · .edge() · src/model.rs L164
- ← references · .page() · src/model.rs L146
- ← references · .reset() · src/model.rs L108
- ← references · .restore() · src/model.rs L111
- ← references · .step() · src/model.rs L121
- → method · .action() · src/model.rs L38

### .action() · [src/model.rs:38](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L38)

`src_model_entry_action` · группа 22

- ← method · Entry · src/model.rs L28

### Request · [src/model.rs:52](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L52)

`src_model_request` · группа 22

- ← references · Event · src/backend.rs L5
- → references · Entry · src/model.rs L28

### Reply · [src/model.rs:62](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L62)

`src_model_reply` · группа 2


### catalog() · [src/model.rs:69](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L69)

`src_model_catalog` · группа 22

- ← calls · run() · src/main.rs L182
- ← calls · all_legacy_sections_have_help_and_unique_routes() · src/model.rs L204
- ← calls · empty_menu_and_headers_are_not_actions() · src/model.rs L196
- ← calls · selection_skips_headers_and_wraps() · src/model.rs L176
- ← calls · search_keeps_action_ids_and_matches_russian_or_original_labels() · src/ui.rs L457
- ← calls · snapshot() · src/ui.rs L423
- → references · Entry · src/model.rs L28

### clean() · [src/model.rs:73](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L73)

`src_model_clean` · группа 40

- ← calls · parse_line() · src/backend.rs L10
- ← calls · discover_all_display_adapters() · src/gpu.rs L908
- ← calls · resolve_gpu_target() · src/gpu.rs L362
- ← calls · collect_class_drivers() · src/inspector.rs L590
- ← calls · .event() · src/journal.rs L52
- ← calls · .output() · src/journal.rs L66
- ← calls · label() · src/model.rs L78
- ← calls · discover_wired_adapters() · src/network.rs L363
- ← calls · decode_utf16_bytes() · src/power_manager.rs L581
- ← calls · rename_scheme() · src/power_manager.rs L966
- ← calls · parse_schemes() · src/power.rs L70
- ← calls · frame() · src/ui.rs L75
- ← calls · input_frame() · src/ui.rs L203
- ← ?calls · device_text_cannot_inject_terminal_escape_sequences() · src/model.rs L216

### label() · [src/model.rs:78](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L78)

`src_model_label` · группа 25

- → calls · clean() · src/model.rs L73
- ← calls · frame() · src/ui.rs L75
- ← calls · matching_entries() · src/ui.rs L57

### Selection · [src/model.rs:104](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L104)

`src_model_selection` · группа 22

- → method · .reset() · src/model.rs L108
- → method · .restore() · src/model.rs L111
- → method · .step() · src/model.rs L121
- → method · .page() · src/model.rs L146
- → method · .edge() · src/model.rs L164

### .reset() · [src/model.rs:108](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L108)

`src_model_selection_reset` · группа 22

- ← calls · .restore() · src/model.rs L111
- ← calls · selection_skips_headers_and_wraps() · src/model.rs L176
- ← calls · .step() · src/model.rs L121
- → references · Entry · src/model.rs L28
- ← method · Selection · src/model.rs L104

### .restore() · [src/model.rs:111](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L111)

`src_model_selection_restore` · группа 22

- → calls · .reset() · src/model.rs L108
- ← calls · selection_skips_headers_and_wraps() · src/model.rs L176
- → references · Entry · src/model.rs L28
- ← method · Selection · src/model.rs L104

### .step() · [src/model.rs:121](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L121)

`src_model_selection_step` · группа 22

- ← calls · empty_menu_and_headers_are_not_actions() · src/model.rs L196
- ← calls · selection_skips_headers_and_wraps() · src/model.rs L176
- → calls · .reset() · src/model.rs L108
- → references · Entry · src/model.rs L28
- ← method · Selection · src/model.rs L104

### .page() · [src/model.rs:146](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L146)

`src_model_selection_page` · группа 22

- ← calls · selection_skips_headers_and_wraps() · src/model.rs L176
- → references · Entry · src/model.rs L28
- ← method · Selection · src/model.rs L104

### .edge() · [src/model.rs:164](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L164)

`src_model_selection_edge` · группа 22

- ← calls · selection_skips_headers_and_wraps() · src/model.rs L176
- → references · Entry · src/model.rs L28
- ← method · Selection · src/model.rs L104

### selection_skips_headers_and_wraps() · [src/model.rs:176](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L176)

`src_model_selection_skips_headers_and_wraps` · группа 22

- → calls · catalog() · src/model.rs L69
- → calls · .reset() · src/model.rs L108
- → calls · .step() · src/model.rs L121
- → calls · .edge() · src/model.rs L164
- → calls · .page() · src/model.rs L146
- → calls · .restore() · src/model.rs L111

### empty_menu_and_headers_are_not_actions() · [src/model.rs:196](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L196)

`src_model_empty_menu_and_headers_are_not_actions` · группа 22

- → calls · catalog() · src/model.rs L69
- → calls · .step() · src/model.rs L121

### all_legacy_sections_have_help_and_unique_routes() · [src/model.rs:204](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L204)

`src_model_all_legacy_sections_have_help_and_unique_routes` · группа 22

- → calls · catalog() · src/model.rs L69

### device_text_cannot_inject_terminal_escape_sequences() · [src/model.rs:216](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/model.rs#L216)

`src_model_device_text_cannot_inject_terminal_escape_sequences` · группа 40

- → ?calls · clean() · src/model.rs L73
