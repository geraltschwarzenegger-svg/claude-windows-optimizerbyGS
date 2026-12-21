# src/studio_pages.rs

Железо, Игры, Вид и время, строки, переключатели, запуск встроенных и внешних действий.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/gui.rs (5), src/tweaks.rs (3), src/gpu.rs (1)

**Входящие явные связи** · src/extra_pages.rs (5), src/gui.rs (4)

**Требуют проверки** · src/ui.rs (14), src/extra_pages.rs (12), src/gui.rs (11), src/registry.rs (2)

## Действия

- Главная · Мало места · «Освободить место» — Переход
- Железо · Первым для AMD · драйвер чипсета, «Установить / Открыть amd.com» — Нет реализации
- Железо · Модель NVIDIA · «Переустановить / Обновить драйвер / Собрать и поставить» — Частично
- Железо · «Профиль LLC» · «Применить» — Частично
- Железо · NVIDIA App · «Поставить / Открыть nvidia.com» — Переход
- Железо · Драйвер Radeon · «Установить / Открыть amd.com» — Частично
- Железо · Adrenalin без лишнего · «Применить» — Нет реализации
- Железо · Экран · монитор и текущий режим, «Выставить максимум» — Реализовано
- Железо · G-SYNC · тумблер — Переход
- Железо · Насыщенность · ползунок и процент — Переход
- Железо · Масштабирование · список и «Применить» — Переход
- Железо · Звук и устройства · флажки выходов и микрофонов, «Применить» — Переход
- Железо · В строках звука · «Без улучшений» — Переход
- Железо · Энергосбережение устройств · «Выключить» — Переход
- Железо · Копия NVIDIA — Studio
- Железо · LLC Balanced / Ultimate — Studio
- Железо · Вернуть предыдущую схему — Studio
- Железо · GPU Studio — Studio
- Железо · Сеть — Studio
- Железо · Сравнение и редактор AC/DC — Studio
- Игры · Game Bar · тумблер — Частично
- Игры · Приложение Xbox · «Поставить / Удалить» — Переход
- Игры · Сбросить кэш шейдеров · «Сбросить» — Переход
- Игры · Выключить MPO · тумблер — Частично
- Игры · Настройки под игры · режим питания видеокарты, список и «Применить» — Переход
- Игры · Кэш шейдеров без лимита · тумблер — Переход
- Игры · Приоритет активного окна · тумблер — Переход
- Игры · Сжатие памяти · тумблер — Нет реализации
- Игры · Малый буфер звука · тумблер — Переход
- Игры · Выключить модерацию прерываний · тумблер — Реализовано
- Игры · Wi-Fi Intel · искать сети реже — Нет реализации
- Игры · Ноутбук от сети · максимальная производительность — Нет реализации
- Windows · Microsoft Store — Переход
- Windows · Bluetooth — Переход
- Windows · Автообновление Windows — Переход
- Windows · Драйверы через Windows Update — Переход
- Обслуживание · Системный диск · свободно из общего, «Освободить место» — Переход
- Обслуживание · Строка автозагрузки · тумблер — Переход
- Обслуживание · Резерв Windows и медиасеансы — Studio
- Вид и время · Оформление · три миниатюры слева направо «Синее», «Черное», «Светлое» — Частично
- Вид и время · Прозрачность панели задач · ползунок с процентом — Переход
- Вид и время · StartAllBack · «Поставить / Удалить» — Переход
- Вид и время · Часовой пояс · список и «Применить» — Переход

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### studio_pages.rs · [src/studio_pages.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L1)

`src_studio_pages` · группа 17


### Mark · [src/studio_pages.rs:7](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L7)

`src_studio_pages_mark` · группа 29

- ← references · .link_row() · src/studio_pages.rs L314
- ← references · row() · src/studio_pages.rs L205
- ← references · symbol() · src/studio_pages.rs L23
- → case_of · Pad · src/studio_pages.rs L10
- → case_of · Monitor · src/studio_pages.rs L11
- → case_of · Audio · src/studio_pages.rs L12
- → case_of · Bolt · src/studio_pages.rs L13
- → case_of · Driver · src/studio_pages.rs L14
- → case_of · Gear · src/studio_pages.rs L15
- → case_of · Network · src/studio_pages.rs L16
- → case_of · Music · src/studio_pages.rs L17
- → case_of · Timer · src/studio_pages.rs L18
- → case_of · Disk · src/studio_pages.rs L19
- → case_of · Palette · src/studio_pages.rs L20
- → case_of · Shuffle · src/studio_pages.rs L8
- → case_of · Chip · src/studio_pages.rs L9

### Shuffle · [src/studio_pages.rs:8](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L8)

`src_studio_pages_mark_shuffle` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Chip · [src/studio_pages.rs:9](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L9)

`src_studio_pages_mark_chip` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Pad · [src/studio_pages.rs:10](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L10)

`src_studio_pages_mark_pad` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Monitor · [src/studio_pages.rs:11](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L11)

`src_studio_pages_mark_monitor` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Audio · [src/studio_pages.rs:12](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L12)

`src_studio_pages_mark_audio` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Bolt · [src/studio_pages.rs:13](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L13)

`src_studio_pages_mark_bolt` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Driver · [src/studio_pages.rs:14](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L14)

`src_studio_pages_mark_driver` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Gear · [src/studio_pages.rs:15](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L15)

`src_studio_pages_mark_gear` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Network · [src/studio_pages.rs:16](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L16)

`src_studio_pages_mark_network` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Music · [src/studio_pages.rs:17](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L17)

`src_studio_pages_mark_music` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Timer · [src/studio_pages.rs:18](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L18)

`src_studio_pages_mark_timer` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Disk · [src/studio_pages.rs:19](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L19)

`src_studio_pages_mark_disk` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### Palette · [src/studio_pages.rs:20](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L20)

`src_studio_pages_mark_palette` · группа 29

- ← case_of · Mark · src/studio_pages.rs L7

### symbol() · [src/studio_pages.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L23)

`src_studio_pages_symbol` · группа 17

- ← calls · nav_symbol() · src/studio_pages.rs L171
- ← calls · row() · src/studio_pages.rs L205
- → references · Mark · src/studio_pages.rs L7
- → references · Color32 · внешний символ
- → ?references · Ui · src/ui.rs L244
- → ?calls · frame() · src/ui.rs L75

### nav_symbol() · [src/studio_pages.rs:171](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L171)

`src_studio_pages_nav_symbol` · группа 17

- ← calls · draw_nav_icon() · src/gui.rs L6088
- → calls · symbol() · src/studio_pages.rs L23
- → references · Color32 · внешний символ
- → ?references · NavTab · src/gui.rs L74
- → ?references · Ui · src/ui.rs L244

### group() · [src/studio_pages.rs:183](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L183)

`src_studio_pages_group` · группа 17

- ← calls · .games() · src/studio_pages.rs L652
- ← calls · .hardware() · src/studio_pages.rs L336
- ← calls · .health_rows() · src/studio_pages.rs L918
- ← calls · .look() · src/studio_pages.rs L840
- → ?references · Ui · src/ui.rs L244
- ← ?calls · .experiments() · src/extra_pages.rs L368
- ← ?calls · .home() · src/extra_pages.rs L99
- ← ?calls · .maintenance() · src/extra_pages.rs L318
- ← ?calls · .system_page() · src/extra_pages.rs L191

### heading() · [src/studio_pages.rs:195](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L195)

`src_studio_pages_heading` · группа 17

- ← calls · .games() · src/studio_pages.rs L652
- ← calls · .hardware() · src/studio_pages.rs L336
- ← calls · .health_rows() · src/studio_pages.rs L918
- → ?references · Ui · src/ui.rs L244
- ← ?calls · .home() · src/extra_pages.rs L99
- ← ?calls · .system_page() · src/extra_pages.rs L191
- → ?calls · semibold() · src/gui.rs L379

### row() · [src/studio_pages.rs:205](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L205)

`src_studio_pages_row` · группа 17

- ← calls · .games() · src/studio_pages.rs L652
- ← calls · .hardware() · src/studio_pages.rs L336
- ← calls · .health_rows() · src/studio_pages.rs L918
- ← calls · .link_row() · src/studio_pages.rs L314
- ← calls · .look() · src/studio_pages.rs L840
- → calls · symbol() · src/studio_pages.rs L23
- → references · Mark · src/studio_pages.rs L7
- → ?references · Ui · src/ui.rs L244
- ← ?calls · .experiments() · src/extra_pages.rs L368
- ← ?calls · .home() · src/extra_pages.rs L99
- ← ?calls · .maintenance() · src/extra_pages.rs L318
- ← ?calls · .system_page() · src/extra_pages.rs L191
- → ?calls · semibold() · src/gui.rs L379

### action() · [src/studio_pages.rs:254](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L254)

`src_studio_pages_action` · группа 17

- ← calls · .games() · src/studio_pages.rs L652
- ← calls · .hardware() · src/studio_pages.rs L336
- ← calls · .link_row() · src/studio_pages.rs L314
- ← calls · .quick_tool() · src/studio_pages.rs L330
- → ?references · Ui · src/ui.rs L244
- → ?calls · semibold() · src/gui.rs L379

### switch() · [src/studio_pages.rs:271](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L271)

`src_studio_pages_switch` · группа 17

- ← calls · .games() · src/studio_pages.rs L652
- → ?references · Ui · src/ui.rs L244
- ← ?calls · .experiments() · src/extra_pages.rs L368
- ← ?calls · .system_page() · src/extra_pages.rs L191

### ExovanceGuiApp · [src/studio_pages.rs:313](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L313)

`src_studio_pages_exovanceguiapp` · группа 17

- → method · .link_row() · src/studio_pages.rs L314
- → method · .quick_tool() · src/studio_pages.rs L330
- → method · .hardware() · src/studio_pages.rs L336
- → method · .games() · src/studio_pages.rs L652
- → method · .look() · src/studio_pages.rs L840
- → method · .health_rows() · src/studio_pages.rs L918

### .link_row() · [src/studio_pages.rs:314](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L314)

`src_studio_pages_exovanceguiapp_link_row` · группа 17

- ← calls · .home() · src/extra_pages.rs L99
- ← calls · .system_page() · src/extra_pages.rs L191
- ← calls · .games() · src/studio_pages.rs L652
- ← calls · .hardware() · src/studio_pages.rs L336
- → calls · row() · src/studio_pages.rs L205
- → calls · action() · src/studio_pages.rs L254
- → references · Mark · src/studio_pages.rs L7
- ← method · ExovanceGuiApp · src/studio_pages.rs L313
- → ?references · NavTab · src/gui.rs L74
- → ?references · Ui · src/ui.rs L244

### .quick_tool() · [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330)

`src_studio_pages_exovanceguiapp_quick_tool` · группа 17

- ← calls · .maintenance() · src/extra_pages.rs L318
- ← calls · .system_page() · src/extra_pages.rs L191
- ← calls · .games() · src/studio_pages.rs L652
- ← calls · .hardware() · src/studio_pages.rs L336
- ← calls · .health_rows() · src/studio_pages.rs L918
- ← calls · .look() · src/studio_pages.rs L840
- → calls · action() · src/studio_pages.rs L254
- ← method · ExovanceGuiApp · src/studio_pages.rs L313
- → ?references · Ui · src/ui.rs L244

### .hardware() · [src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336)

`src_studio_pages_exovanceguiapp_hardware` · группа 17

- ← calls · .update() · src/gui.rs L2166
- → calls · .t() · src/gui.rs L603
- → calls · group() · src/studio_pages.rs L183
- → calls · format_nvidia_driver_version() · src/gpu.rs L839
- → calls · row() · src/studio_pages.rs L205
- → calls · .quick_tool() · src/studio_pages.rs L330
- → calls · action() · src/studio_pages.rs L254
- → calls · .select_gpu() · src/gui.rs L3487
- → calls · .link_row() · src/studio_pages.rs L314
- → calls · heading() · src/studio_pages.rs L195
- ← method · ExovanceGuiApp · src/studio_pages.rs L313
- → ?references · Ui · src/ui.rs L244
- → ?calls · section_header() · src/gui.rs L6531

### .games() · [src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652)

`src_studio_pages_exovanceguiapp_games` · группа 17

- ← calls · .update() · src/gui.rs L2166
- → calls · .t() · src/gui.rs L603
- → calls · group() · src/studio_pages.rs L183
- → calls · game_bar_enable_ops() · src/tweaks.rs L204
- → calls · game_bar_disable_ops() · src/tweaks.rs L200
- → calls · matches_live() · src/studio_pages.rs L971
- → calls · row() · src/studio_pages.rs L205
- → calls · action() · src/studio_pages.rs L254
- → calls · switch() · src/studio_pages.rs L271
- → calls · .quick_tool() · src/studio_pages.rs L330
- → calls · mpo_disable_ops() · src/tweaks.rs L107
- → calls · heading() · src/studio_pages.rs L195
- → calls · .link_row() · src/studio_pages.rs L314
- ← method · ExovanceGuiApp · src/studio_pages.rs L313
- → ?references · Ui · src/ui.rs L244
- → ?calls · section_header() · src/gui.rs L6531

### .look() · [src/studio_pages.rs:840](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L840)

`src_studio_pages_exovanceguiapp_look` · группа 17

- ← calls · .update() · src/gui.rs L2166
- → calls · .t() · src/gui.rs L603
- → calls · group() · src/studio_pages.rs L183
- → calls · .quick_tool() · src/studio_pages.rs L330
- → calls · row() · src/studio_pages.rs L205
- ← method · ExovanceGuiApp · src/studio_pages.rs L313
- → ?references · Ui · src/ui.rs L244
- → ?calls · section_header() · src/gui.rs L6531
- → ?calls · semibold() · src/gui.rs L379
- → ?calls · draw_ribbon() · src/gui.rs L6444
- → ?calls · draw_exovance_emblem() · src/gui.rs L5959

### .health_rows() · [src/studio_pages.rs:918](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L918)

`src_studio_pages_exovanceguiapp_health_rows` · группа 17

- ← calls · .maintenance() · src/extra_pages.rs L318
- → calls · .t() · src/gui.rs L603
- → calls · heading() · src/studio_pages.rs L195
- → calls · group() · src/studio_pages.rs L183
- → calls · row() · src/studio_pages.rs L205
- → calls · .quick_tool() · src/studio_pages.rs L330
- ← method · ExovanceGuiApp · src/studio_pages.rs L313
- → ?references · Ui · src/ui.rs L244

### matches_live() · [src/studio_pages.rs:971](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L971)

`src_studio_pages_matches_live` · группа 17

- ← calls · .games() · src/studio_pages.rs L652
- → ?references · RegEntryAudit · src/registry.rs L65
- → ?references · RegEntrySpec · src/registry.rs L152
