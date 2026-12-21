# src/journal.rs

Папки сеансов, события и текстовый отчёт. Журнал и файлы восстановления выполняют разные задачи.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/journal.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/model.rs (2)

**Входящие явные связи** · src/tweaks.rs (13), src/power.rs (9), src/power_manager.rs (6), src/gpu.rs (2), src/launchers.rs (2), src/main.rs (2), src/network.rs (2), src/gui.rs (1)

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### journal.rs · [src/journal.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/journal.rs#L1)

`src_journal` · группа 2


### Journal · [src/journal.rs:9](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/journal.rs#L9)

`src_journal_journal` · группа 1

- → references · File · внешний символ
- ← references · log_failures() · src/gui.rs L949
- ← references · apply_gpu_action() · src/gpu.rs L1017
- ← references · run_gpu_menu() · src/gpu.rs L1072
- ← references · apply_highest_refresh_rate() · src/launchers.rs L411
- ← references · launch_tool_by_id() · src/launchers.rs L343
- ← references · status() · src/main.rs L121
- ← references · status_for() · src/main.rs L341
- ← references · apply_network_mode() · src/network.rs L623
- ← references · run_network_menu() · src/network.rs L679
- ← references · activate() · src/power.rs L416
- ← references · activate_llc_balanced() · src/power.rs L263
- ← references · backup_active_scheme() · src/power.rs L174
- ← references · check_hiberboot_and_log() · src/power.rs L208
- ← references · checked_change() · src/power.rs L340
- ← references · apply_esports_baseline() · src/power_manager.rs L425
- ← references · browse_subgroups_and_settings() · src/power_manager.rs L1162
- ← references · edit_single_setting() · src/power_manager.rs L1064
- ← references · run_power_manager_menu() · src/power_manager.rs L1442
- ← references · run_quick_toggles() · src/power_manager.rs L1277
- ← references · unhide_all_power_settings() · src/power_manager.rs L501
- ← references · run_logged_power_command() · src/power.rs L228
- ← references · run_power_menu() · src/power.rs L462
- ← references · switch_back() · src/power.rs L389
- ← references · verify_activation() · src/power.rs L242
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
- ← references · status() · src/tweaks.rs L519
- → method · .create() · src/journal.rs L19
- → method · .event() · src/journal.rs L52
- → method · .output() · src/journal.rs L66

### .create() · [src/journal.rs:19](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/journal.rs#L19)

`src_journal_journal_create` · группа 40

- → calls · .event() · src/journal.rs L52
- ← method · Journal · src/journal.rs L9

### .event() · [src/journal.rs:52](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/journal.rs#L52)

`src_journal_journal_event` · группа 40

- ← calls · .create() · src/journal.rs L19
- → calls · clean() · src/model.rs L73
- → calls · .output() · src/journal.rs L66
- → references · Value · внешний символ
- ← method · Journal · src/journal.rs L9

### .output() · [src/journal.rs:66](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/journal.rs#L66)

`src_journal_journal_output` · группа 40

- ← calls · .event() · src/journal.rs L52
- → calls · clean() · src/model.rs L73
- ← method · Journal · src/journal.rs L9
