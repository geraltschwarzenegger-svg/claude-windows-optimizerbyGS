# src/host.rs

Разрешение системных путей, проверка платформы, UAC, запуск системных утилит.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Входящие явные связи** · src/power_manager.rs (7), src/gui.rs (6), src/main.rs (4), src/launchers.rs (4), src/power.rs (4), src/health.rs (3), src/inspector.rs (2), src/diagnostics.rs (1), src/nvidia.rs (1), src/extra_pages.rs (1)

**Требуют проверки** · src/registry.rs (1)

## Пройденные тесты этого файла

- ‘host::tests::quotes_paths_with_spaces_and_quotes’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### host.rs · [src/host.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L1)

`src_host` · группа 2


### system_program() · [src/host.rs:10](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L10)

`src_host_system_program` · группа 2

- ← calls · read_reserve() · src/health.rs L96
- ← calls · run() · src/host.rs L220
- → calls · require_windows() · src/host.rs L72
- ← calls · launch_tool_by_id() · src/launchers.rs L343
- ← calls · run() · src/main.rs L182
- ← calls · session() · src/nvidia.rs L224
- ← calls · run_power_menu() · src/power.rs L462

### windows_x64() · [src/host.rs:34](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L34)

`src_host_windows_x64` · группа 2

- ← calls · require_windows() · src/host.rs L72
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- ← calls · run() · src/main.rs L182

### data_root() · [src/host.rs:39](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L39)

`src_host_data_root` · группа 2

- ← calls · collect() · src/diagnostics.rs L103
- ← calls · .new() · src/gui.rs L513
- → calls · require_windows() · src/host.rs L72
- ← calls · run() · src/main.rs L182

### require_windows() · [src/host.rs:72](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L72)

`src_host_require_windows` · группа 2

- ← calls · data_root() · src/host.rs L39
- ← calls · open_folder() · src/host.rs L239
- → calls · windows_x64() · src/host.rs L34
- ← calls · run() · src/host.rs L220
- ← calls · system_program() · src/host.rs L10
- ← calls · apply_highest_refresh_rate() · src/launchers.rs L411
- ← calls · launch_tool_by_id() · src/launchers.rs L343
- ← calls · run() · src/main.rs L182

### is_admin() · [src/host.rs:79](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L79)

`src_host_is_admin` · группа 9

- ← calls · .plan_details() · src/extra_pages.rs L4
- ← calls · .dispatch() · src/gui.rs L798
- ← calls · .render_sidebar() · src/gui.rs L2414
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · reserve() · src/health.rs L80
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- ← calls · embedded_exovance_v2_pow_imports_and_matches_baseline_when_elevated() · src/power_manager.rs L1871

### quote_win_arg() · [src/host.rs:104](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L104)

`src_host_quote_win_arg` · группа 2

- ← ?calls · quotes_paths_with_spaces_and_quotes() · src/host.rs L174
- ← ?calls · relaunch_as_admin() · src/host.rs L137

### relaunch_as_admin() · [src/host.rs:137](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L137)

`src_host_relaunch_as_admin` · группа 2

- ← calls · .dispatch() · src/gui.rs L798
- → ?calls · to_wide() · src/registry.rs L824
- → ?calls · quote_win_arg() · src/host.rs L104

### quotes_paths_with_spaces_and_quotes() · [src/host.rs:174](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L174)

`src_host_quotes_paths_with_spaces_and_quotes` · группа 2

- → ?calls · quote_win_arg() · src/host.rs L104

### decode() · [src/host.rs:184](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L184)

`src_host_decode` · группа 2

- ← ?calls · output_text() · src/host.rs L217

### output_text() · [src/host.rs:217](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L217)

`src_host_output_text` · группа 2

- ← calls · read_reserve() · src/health.rs L96
- ← calls · run() · src/host.rs L220
- → references · Output · внешний символ
- → ?calls · decode() · src/host.rs L184

### run() · [src/host.rs:220](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L220)

`src_host_run` · группа 34

- → calls · require_windows() · src/host.rs L72
- → calls · system_program() · src/host.rs L10
- → calls · output_text() · src/host.rs L217
- ← calls · delete_scheme() · src/power_manager.rs L980
- ← calls · duplicate_scheme() · src/power_manager.rs L955
- ← calls · embedded_exovance_v2_pow_imports_and_matches_baseline_when_elevated() · src/power_manager.rs L1871
- ← calls · export_scheme_pow() · src/power_manager.rs L991
- ← calls · import_scheme_pow() · src/power_manager.rs L1014
- ← calls · rename_scheme() · src/power_manager.rs L966
- ← calls · run_power_menu() · src/power.rs L462
- ← calls · .command() · src/power.rs L109

### open_folder() · [src/host.rs:239](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L239)

`src_host_open_folder` · группа 2

- ← calls · worker_loop() · src/gui.rs L988
- → calls · require_windows() · src/host.rs L72

### resolve_resource() · [src/host.rs:252](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/host.rs#L252)

`src_host_resolve_resource` · группа 3

- ← calls · resolve_kit_app() · src/launchers.rs L92
- ← calls · source_file() · src/power.rs L457
