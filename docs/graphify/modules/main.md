# src/main.rs

CLI, --demo, --demo-review, --diagnose и вход в eframe. Классическое меню доступно для чтения.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/host.rs (4), src/diagnostics.rs (2), src/journal.rs (2), src/bundle.rs (1), src/gui.rs (1), src/model.rs (1), src/power.rs (1), src/gpu.rs (1), src/network.rs (1), src/tweaks.rs (1)

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### main.rs · [src/main.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L1)

`src_main` · группа 2


### Args · [src/main.rs:45](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L45)

`src_main_args` · группа 2

- ← references · run() · src/main.rs L182

### attach_console_if_cli() · [src/main.rs:95](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L95)

`src_main_attach_console_if_cli` · группа 2

- ← calls · main() · src/main.rs L169

### status() · [src/main.rs:121](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L121)

`src_main_status` · группа 2

- ← calls · status_for() · src/main.rs L341
- → references · Journal · src/journal.rs L9

### overview() · [src/main.rs:128](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L128)

`src_main_overview` · группа 2

- ← calls · run() · src/main.rs L182
- → references · Bundle · src/bundle.rs L23

### main() · [src/main.rs:169](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L169)

`src_main_main` · группа 2

- → calls · attach_console_if_cli() · src/main.rs L95
- → calls · run() · src/main.rs L182
- → references · ExitCode · внешний символ

### run() · [src/main.rs:182](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L182)

`src_main_run` · группа 2

- ← calls · main() · src/main.rs L169
- → calls · require_windows() · src/host.rs L72
- → calls · collect() · src/diagnostics.rs L103
- → calls · save_new() · src/diagnostics.rs L296
- → calls · windows_x64() · src/host.rs L34
- → calls · run() · src/gui.rs L330
- → calls · catalog() · src/model.rs L69
- → calls · data_root() · src/host.rs L39
- → calls · overview() · src/main.rs L128
- → calls · system_program() · src/host.rs L10
- → calls · run_power_menu() · src/power.rs L462
- → calls · run_gpu_menu() · src/gpu.rs L1072
- → calls · run_network_menu() · src/network.rs L679
- → calls · handle_route() · src/tweaks.rs L1133
- → calls · status_for() · src/main.rs L341
- → references · Args · src/main.rs L45

### status_for() · [src/main.rs:341](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L341)

`src_main_status_for` · группа 2

- ← calls · run() · src/main.rs L182
- → calls · status() · src/main.rs L121
- → references · Journal · src/journal.rs L9
