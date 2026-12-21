# src/launchers.rs

Переходы по разрешённым системным URI, проверка видеорежима и смена частоты конкретного выхода.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/host.rs (4), src/journal.rs (2), src/bundle.rs (1)

**Входящие явные связи** · src/equipment.rs (2), src/inspector.rs (2), src/gui.rs (2)

**Требуют проверки** · src/gui.rs (1)

## Действия

- Главная · Мало места · «Освободить место» — Переход
- Железо · NVIDIA App · «Поставить / Открыть nvidia.com» — Переход
- Железо · Экран · монитор и текущий режим, «Выставить максимум» — Реализовано
- Железо · G-SYNC · тумблер — Переход
- Железо · Насыщенность · ползунок и процент — Переход
- Железо · Масштабирование · список и «Применить» — Переход
- Железо · Звук и устройства · флажки выходов и микрофонов, «Применить» — Переход
- Железо · В строках звука · «Без улучшений» — Переход
- Железо · Энергосбережение устройств · «Выключить» — Переход
- Игры · Приложение Xbox · «Поставить / Удалить» — Переход
- Игры · Сбросить кэш шейдеров · «Сбросить» — Переход
- Игры · Настройки под игры · режим питания видеокарты, список и «Применить» — Переход
- Игры · Кэш шейдеров без лимита · тумблер — Переход
- Игры · Малый буфер звука · тумблер — Переход
- Windows · Microsoft Store — Переход
- Windows · Bluetooth — Переход
- Windows · Microsoft Defender и * дополнительная карточка «Открыть» — Только просмотр
- Windows · Целостность памяти (VBS) — Только просмотр
- Windows · Автообновление Windows — Переход
- Windows · Драйверы через Windows Update — Переход
- Windows · Брандмауэр Windows — Только просмотр
- Windows · Проверка CFG в программах — Только просмотр
- Windows · Защиты процессов — Только просмотр
- Обслуживание · Системный диск · свободно из общего, «Освободить место» — Переход
- Обслуживание · Строка автозагрузки · тумблер — Переход
- Вид и время · Прозрачность панели задач · ползунок с процентом — Переход
- Вид и время · StartAllBack · «Поставить / Удалить» — Переход
- Вид и время · Часовой пояс · список и «Применить» — Переход

## Пройденные тесты этого файла

- ‘launchers::tests::disp_change_codes_map_cleanly’
- ‘launchers::tests::refresh_requires_a_matching_active_mode_and_never_downgrades’
- ‘launchers::tests::refresh_verification_requires_exact_readback’
- ‘launchers::tests::resolves_kit_apps_from_resources_or_fallback’
- ‘launchers::tests::selects_highest_refresh_rate_with_resolution_and_progressive_tiebreakers’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### launchers.rs · [src/launchers.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L1)

`src_launchers` · группа 3


### DisplayMode · [src/launchers.rs:9](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L9)

`src_launchers_displaymode` · группа 3

- ← references · mode() · src/equipment.rs L194
- ← references · best_at_current_settings() · src/launchers.rs L43
- ← references · enumerate_modes() · src/launchers.rs L150
- ← references · read_current_mode() · src/launchers.rs L138
- ← references · select_best_display_mode() · src/launchers.rs L30
- ← references · verify_display_mode() · src/launchers.rs L64
- ← references · update_rate() · src/equipment.rs L158
- ← references · build_target_devmode() · src/launchers.rs L163
- ← references · mode_from_devmode() · src/launchers.rs L127
- → method · .pixels() · src/launchers.rs L19
- → method · .is_progressive() · src/launchers.rs L23

### .pixels() · [src/launchers.rs:19](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L19)

`src_launchers_displaymode_pixels` · группа 3

- ← calls · select_best_display_mode() · src/launchers.rs L30
- ← method · DisplayMode · src/launchers.rs L9

### .is_progressive() · [src/launchers.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L23)

`src_launchers_displaymode_is_progressive` · группа 3

- ← calls · select_best_display_mode() · src/launchers.rs L30
- ← method · DisplayMode · src/launchers.rs L9

### select_best_display_mode() · [src/launchers.rs:30](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L30)

`src_launchers_select_best_display_mode` · группа 3

- ← calls · best_at_current_settings() · src/launchers.rs L43
- → calls · .is_progressive() · src/launchers.rs L23
- → calls · .pixels() · src/launchers.rs L19
- ← calls · selects_highest_refresh_rate_with_resolution_and_progressive_tiebreakers() · src/launchers.rs L447
- → references · DisplayMode · src/launchers.rs L9

### best_at_current_settings() · [src/launchers.rs:43](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L43)

`src_launchers_best_at_current_settings` · группа 3

- ← calls · apply_display() · src/launchers.rs L201
- → calls · select_best_display_mode() · src/launchers.rs L30
- ← calls · list_displays() · src/launchers.rs L297
- → references · DisplayMode · src/launchers.rs L9
- ← ?calls · refresh_requires_a_matching_active_mode_and_never_downgrades() · src/launchers.rs L494

### verify_display_mode() · [src/launchers.rs:64](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L64)

`src_launchers_verify_display_mode` · группа 3

- ← calls · apply_display() · src/launchers.rs L201
- → references · DisplayMode · src/launchers.rs L9
- ← ?calls · refresh_verification_requires_exact_readback() · src/launchers.rs L554

### format_disp_change_code() · [src/launchers.rs:77](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L77)

`src_launchers_format_disp_change_code` · группа 3

- ← ?calls · disp_change_codes_map_cleanly() · src/launchers.rs L581

### resolve_kit_app() · [src/launchers.rs:92](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L92)

`src_launchers_resolve_kit_app` · группа 3

- → calls · resolve_resource() · src/host.rs L252
- ← calls · resolves_kit_apps_from_resources_or_fallback() · src/launchers.rs L589

### to_wide_null() · [src/launchers.rs:112](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L112)

`src_launchers_to_wide_null` · группа 3

- ← calls · apply_display() · src/launchers.rs L201
- ← calls · list_displays() · src/launchers.rs L297

### from_wide_z() · [src/launchers.rs:116](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L116)

`src_launchers_from_wide_z` · группа 3

- ← calls · attached_displays() · src/launchers.rs L175

### zeroed_devmode() · [src/launchers.rs:121](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L121)

`src_launchers_zeroed_devmode` · группа 3

- ← calls · build_target_devmode() · src/launchers.rs L163
- ← calls · enumerate_modes() · src/launchers.rs L150
- ← calls · read_current_mode() · src/launchers.rs L138
- → references · DEVMODEW · внешний символ

### mode_from_devmode() · [src/launchers.rs:127](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L127)

`src_launchers_mode_from_devmode` · группа 3

- ← calls · enumerate_modes() · src/launchers.rs L150
- ← calls · read_current_mode() · src/launchers.rs L138
- → references · DEVMODEW · внешний символ
- → references · DisplayMode · src/launchers.rs L9

### read_current_mode() · [src/launchers.rs:138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L138)

`src_launchers_read_current_mode` · группа 3

- ← calls · apply_display() · src/launchers.rs L201
- ← calls · list_displays() · src/launchers.rs L297
- → calls · zeroed_devmode() · src/launchers.rs L121
- → calls · mode_from_devmode() · src/launchers.rs L127
- → references · DisplayMode · src/launchers.rs L9

### enumerate_modes() · [src/launchers.rs:150](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L150)

`src_launchers_enumerate_modes` · группа 3

- ← calls · apply_display() · src/launchers.rs L201
- → calls · zeroed_devmode() · src/launchers.rs L121
- → calls · mode_from_devmode() · src/launchers.rs L127
- ← calls · list_displays() · src/launchers.rs L297
- → references · DisplayMode · src/launchers.rs L9

### build_target_devmode() · [src/launchers.rs:163](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L163)

`src_launchers_build_target_devmode` · группа 3

- ← calls · apply_display() · src/launchers.rs L201
- → calls · zeroed_devmode() · src/launchers.rs L121
- → references · DisplayMode · src/launchers.rs L9
- → references · DEVMODEW · внешний символ

### attached_displays() · [src/launchers.rs:175](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L175)

`src_launchers_attached_displays` · группа 3

- → calls · from_wide_z() · src/launchers.rs L116
- ← calls · list_displays() · src/launchers.rs L297

### apply_display() · [src/launchers.rs:201](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L201)

`src_launchers_apply_display` · группа 3

- → calls · list_displays() · src/launchers.rs L297
- → calls · to_wide_null() · src/launchers.rs L112
- → calls · read_current_mode() · src/launchers.rs L138
- → calls · enumerate_modes() · src/launchers.rs L150
- → calls · best_at_current_settings() · src/launchers.rs L43
- → calls · build_target_devmode() · src/launchers.rs L163
- → calls · verify_display_mode() · src/launchers.rs L64
- ← calls · apply_highest_refresh_rate() · src/launchers.rs L411
- → references · DisplaySnapshot · src/launchers.rs L320

### list_displays() · [src/launchers.rs:297](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L297)

`src_launchers_list_displays` · группа 3

- ← calls · apply_display() · src/launchers.rs L201
- ← calls · list_active_displays() · src/launchers.rs L330
- → calls · attached_displays() · src/launchers.rs L175
- → calls · to_wide_null() · src/launchers.rs L112
- → calls · read_current_mode() · src/launchers.rs L138
- → calls · enumerate_modes() · src/launchers.rs L150
- → calls · best_at_current_settings() · src/launchers.rs L43
- → references · DisplaySnapshot · src/launchers.rs L320

### DisplaySnapshot · [src/launchers.rs:320](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L320)

`src_launchers_displaysnapshot` · группа 3

- ← references · FullPcSnapshot · src/inspector.rs L220
- ← references · list_active_displays() · src/launchers.rs L330
- ← references · list_displays() · src/launchers.rs L297
- ← references · apply_display() · src/launchers.rs L201
- ← references · apply_highest_refresh_rate() · src/launchers.rs L411
- ← ?references · WorkerCommand · src/gui.rs L145

### list_active_displays() · [src/launchers.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L330)

`src_launchers_list_active_displays` · группа 3

- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · list_displays() · src/launchers.rs L297
- → references · DisplaySnapshot · src/launchers.rs L320

### launch_tool_by_id() · [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

`src_launchers_launch_tool_by_id` · группа 2

- ← calls · worker_loop() · src/gui.rs L988
- → calls · require_windows() · src/host.rs L72
- → calls · system_program() · src/host.rs L10
- → references · Bundle · src/bundle.rs L23
- → references · Journal · src/journal.rs L9

### apply_highest_refresh_rate() · [src/launchers.rs:411](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L411)

`src_launchers_apply_highest_refresh_rate` · группа 3

- ← calls · worker_loop() · src/gui.rs L988
- → calls · require_windows() · src/host.rs L72
- → calls · apply_display() · src/launchers.rs L201
- → references · Journal · src/journal.rs L9
- → references · DisplaySnapshot · src/launchers.rs L320
- ← ?calls · highest_refresh_rate_requires_windows_on_non_windows() · src/launchers.rs L606

### selects_highest_refresh_rate_with_resolution_and_progressive_tiebreakers() · [src/launchers.rs:447](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L447)

`src_launchers_selects_highest_refresh_rate_with_resolution_and_progressive_tiebreakers` · группа 3

- → calls · select_best_display_mode() · src/launchers.rs L30

### refresh_requires_a_matching_active_mode_and_never_downgrades() · [src/launchers.rs:494](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L494)

`src_launchers_refresh_requires_a_matching_active_mode_and_never_downgrades` · группа 3

- → ?calls · best_at_current_settings() · src/launchers.rs L43

### refresh_verification_requires_exact_readback() · [src/launchers.rs:554](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L554)

`src_launchers_refresh_verification_requires_exact_readback` · группа 3

- → ?calls · verify_display_mode() · src/launchers.rs L64

### disp_change_codes_map_cleanly() · [src/launchers.rs:581](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L581)

`src_launchers_disp_change_codes_map_cleanly` · группа 3

- → ?calls · format_disp_change_code() · src/launchers.rs L77

### resolves_kit_apps_from_resources_or_fallback() · [src/launchers.rs:589](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L589)

`src_launchers_resolves_kit_apps_from_resources_or_fallback` · группа 3

- → calls · resolve_kit_app() · src/launchers.rs L92

### highest_refresh_rate_requires_windows_on_non_windows() · [src/launchers.rs:606](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L606)

`src_launchers_highest_refresh_rate_requires_windows_on_non_windows` · группа 3

- → ?calls · apply_highest_refresh_rate() · src/launchers.rs L411
