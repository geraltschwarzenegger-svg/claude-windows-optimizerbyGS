# src/bundle.rs

Белый список ресурсов, подготовка отдельной папки при запросе. Только .pow и .nip.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Входящие явные связи** · src/diagnostics.rs (2), src/launchers.rs (1), src/main.rs (1), src/power.rs (1)

## Пройденные тесты этого файла

- ‘bundle::tests::embedded_bundle_is_complete_and_never_replaces_files’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### bundle.rs · [src/bundle.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L1)

`src_bundle` · группа 2


### resources! · [src/bundle.rs:8](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L8)

`src_bundle_macro_resources` · группа 2


### FILES · [src/bundle.rs:14](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L14)

`src_bundle_files` · группа 2


### Bundle · [src/bundle.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L23)

`src_bundle_bundle` · группа 2

- ← references · collect() · src/diagnostics.rs L103
- ← references · collect_with_store() · src/diagnostics.rs L200
- ← references · launch_tool_by_id() · src/launchers.rs L343
- ← references · overview() · src/main.rs L128
- ← references · run_power_menu() · src/power.rs L462
- → method · .new() · src/bundle.rs L29
- → method · .external() · src/bundle.rs L43
- → method · .contains() · src/bundle.rs L47
- → method · .prepare() · src/bundle.rs L54

### .new() · [src/bundle.rs:29](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L29)

`src_bundle_bundle_new` · группа 2

- ← method · Bundle · src/bundle.rs L23

### .external() · [src/bundle.rs:43](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L43)

`src_bundle_bundle_external` · группа 2

- ← calls · .contains() · src/bundle.rs L47
- ← method · Bundle · src/bundle.rs L23

### .contains() · [src/bundle.rs:47](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L47)

`src_bundle_bundle_contains` · группа 2

- → calls · .external() · src/bundle.rs L43
- ← method · Bundle · src/bundle.rs L23

### .prepare() · [src/bundle.rs:54](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L54)

`src_bundle_bundle_prepare` · группа 2

- → calls · unpack() · src/bundle.rs L67
- ← calls · embedded_bundle_is_complete_and_never_replaces_files() · src/bundle.rs L93
- ← method · Bundle · src/bundle.rs L23

### unpack() · [src/bundle.rs:67](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L67)

`src_bundle_unpack` · группа 2

- ← calls · .prepare() · src/bundle.rs L54
- ← ?calls · embedded_bundle_is_complete_and_never_replaces_files() · src/bundle.rs L93

### embedded_bundle_is_complete_and_never_replaces_files() · [src/bundle.rs:93](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/bundle.rs#L93)

`src_bundle_embedded_bundle_is_complete_and_never_replaces_files` · группа 2

- → calls · .prepare() · src/bundle.rs L54
- → ?calls · unpack() · src/bundle.rs L67
