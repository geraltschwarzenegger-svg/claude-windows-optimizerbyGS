# src/gui.rs

Состояние eframe, меню, модальные окна, очередь команд, выполнение в фоне и расширенные панели.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/tweaks.rs (18), src/inspector.rs (14), src/power_manager.rs (14), src/registry.rs (14), src/profile.rs (13), src/gpu.rs (7), src/host.rs (6), src/network.rs (5), src/power.rs (5), src/extra_pages.rs (5), src/demo_review.rs (4), src/studio_pages.rs (4), src/startup.rs (2), src/launchers.rs (2), src/diagnostics.rs (2), src/review_data.rs (1), src/journal.rs (1)

**Входящие явные связи** · src/studio_pages.rs (5), src/extra_pages.rs (4), src/demo_review.rs (1), src/main.rs (1)

**Требуют проверки** · src/ui.rs (42), src/studio_pages.rs (11), src/extra_pages.rs (5), src/nvidia.rs (3), src/startup.rs (3), src/network.rs (2), src/demo_review.rs (1), src/gpu.rs (1), src/launchers.rs (1), src/profile.rs (1), src/registry.rs (1), src/inspector.rs (1)

## Действия

- Окно · Слева 1–7 · Главная → Железо → Игры → Windows → Обслуживание → Вид и время → Эксперименты — Навигация
- Окно · Верх справа · свернуть, закрыть — Частично
- Окно · Диалог над страницей · основное действие, «Отмена», «Понятно» — Реализовано
- Окно · Статус под названием, прогресс в карточке — Частично
- Окно · Нижний баннер «Перезагрузить» — Исключено
- Окно · Верх справа «Вышла …», «Обновить» в уведомлении — Нет реализации
- Окно · Демо и снимки — Studio
- Главная · Верх · кольцо, заголовок, «Проверить сейчас» — Частично
- Главная · Расхождения · «Вернуть настройки» — Частично
- Главная · Новое в автозагрузке · «Показать», «Оставить» — Частично
- Главная · Мало места · «Освободить место» — Переход
- Главная · Отчёт JSON — Studio
- Главная · Сохранить профиль ПК — Studio
- Главная · Восстановление JSON — Studio
- Железо · Модель NVIDIA · «Переустановить / Обновить драйвер / Собрать и поставить» — Частично
- Железо · «Профиль LLC» · «Применить» — Частично
- Железо · NVIDIA App · «Поставить / Открыть nvidia.com» — Переход
- Железо · Драйвер Radeon · «Установить / Открыть amd.com» — Частично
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
- Игры · Малый буфер звука · тумблер — Переход
- Игры · Выключить модерацию прерываний · тумблер — Реализовано
- Windows · Печать — Частично
- Windows · Поиск по файлам — Частично
- Windows · Microsoft Store — Переход
- Windows · Bluetooth — Переход
- Windows · Автообновление Windows — Переход
- Windows · Драйверы через Windows Update — Переход
- Windows · Дополнительно — Studio
- Обслуживание · Системный диск · свободно из общего, «Освободить место» — Переход
- Обслуживание · Что запускается вместе с Windows · «Показать / Обновить» — Частично
- Обслуживание · Строка автозагрузки · тумблер — Переход
- Обслуживание · LLC Optimizer · проверка при входе — Частично
- Вид и время · Оформление · три миниатюры слева направо «Синее», «Черное», «Светлое» — Частично
- Вид и время · Прозрачность панели задач · ползунок с процентом — Переход
- Вид и время · StartAllBack · «Поставить / Удалить» — Переход
- Вид и время · Часовой пояс · список и «Применить» — Переход
- Эксперименты · MMCSS · приоритеты звука и сети, тумблер — Частично
- Эксперименты · «Звук заикается» перед тумблером — Частично
- Дополнительно · Первый запуск · шаг и подсказка, снизу «Назад», «Далее», «Пропустить» — Нет реализации
- Дополнительно · Последний шаг · «Готово» и окно после перезапуска — Нет реализации
- Дополнительно · Уведомления о новой версии — Нет реализации
- Дополнительно · При первом показе и повторной активации — Частично

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### gui.rs · [src/gui.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1)

`src_gui` · группа 7


### SECTIONS · [src/gui.rs:45](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L45)

`src_gui_sections` · группа 24

- → references · NavTab · src/gui.rs L74

### BG_CANVAS · [src/gui.rs:56](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L56)

`src_gui_bg_canvas` · группа 7

- → references · Color32 · внешний символ

### BG_SIDEBAR · [src/gui.rs:57](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L57)

`src_gui_bg_sidebar` · группа 7

- → references · Color32 · внешний символ

### BG_CARD · [src/gui.rs:58](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L58)

`src_gui_bg_card` · группа 7

- → references · Color32 · внешний символ

### BG_CARD_ALT · [src/gui.rs:59](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L59)

`src_gui_bg_card_alt` · группа 7

- → references · Color32 · внешний символ

### BG_INPUT · [src/gui.rs:60](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L60)

`src_gui_bg_input` · группа 7

- → references · Color32 · внешний символ

### BORDER · [src/gui.rs:61](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L61)

`src_gui_border` · группа 7

- → references · Color32 · внешний символ

### ACCENT_VIOLET · [src/gui.rs:62](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L62)

`src_gui_accent_violet` · группа 7

- → references · Color32 · внешний символ

### ACCENT_LAVENDER · [src/gui.rs:63](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L63)

`src_gui_accent_lavender` · группа 7

- → references · Color32 · внешний символ

### ACCENT_CYAN · [src/gui.rs:64](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L64)

`src_gui_accent_cyan` · группа 7

- → references · Color32 · внешний символ

### ACCENT_GPU · [src/gui.rs:65](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L65)

`src_gui_accent_gpu` · группа 7

- → references · Color32 · внешний символ

### ACCENT_PINK · [src/gui.rs:66](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L66)

`src_gui_accent_pink` · группа 7

- → references · Color32 · внешний символ

### ACCENT_AMBER · [src/gui.rs:67](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L67)

`src_gui_accent_amber` · группа 7

- → references · Color32 · внешний символ

### ACCENT_CRIMSON · [src/gui.rs:68](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L68)

`src_gui_accent_crimson` · группа 7

- → references · Color32 · внешний символ

### TEXT_PRIMARY · [src/gui.rs:69](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L69)

`src_gui_text_primary` · группа 7

- → references · Color32 · внешний символ

### TEXT_SECONDARY · [src/gui.rs:70](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L70)

`src_gui_text_secondary` · группа 7

- → references · Color32 · внешний символ

### TEXT_MUTED · [src/gui.rs:71](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L71)

`src_gui_text_muted` · группа 7

- → references · Color32 · внешний символ

### NavTab · [src/gui.rs:74](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L74)

`src_gui_navtab` · группа 24

- ← references · STEPS · src/demo_review.rs L15
- ← references · ExovanceGuiApp · src/gui.rs L266
- ← references · OverviewTile · src/gui.rs L6309
- ← references · SECTIONS · src/gui.rs L45
- ← references · draw_nav_icon() · src/gui.rs L6088
- ← references · section_header() · src/gui.rs L6531
- → case_of · Hardware · src/gui.rs L75
- → case_of · Games · src/gui.rs L76
- → case_of · Look · src/gui.rs L77
- → case_of · Dashboard · src/gui.rs L78
- → case_of · GpuStudio · src/gui.rs L79
- → case_of · WindowsKernel · src/gui.rs L80
- → case_of · Power · src/gui.rs L81
- → case_of · Network · src/gui.rs L82
- → case_of · Services · src/gui.rs L83
- → case_of · System · src/gui.rs L84
- → case_of · Maintenance · src/gui.rs L85
- → case_of · Experiments · src/gui.rs L86
- → case_of · Details · src/gui.rs L87
- → case_of · Recovery · src/gui.rs L88
- ← ?references · .link_row() · src/studio_pages.rs L314
- ← ?references · nav_symbol() · src/studio_pages.rs L171

### Hardware · [src/gui.rs:75](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L75)

`src_gui_navtab_hardware` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Games · [src/gui.rs:76](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L76)

`src_gui_navtab_games` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Look · [src/gui.rs:77](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L77)

`src_gui_navtab_look` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Dashboard · [src/gui.rs:78](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L78)

`src_gui_navtab_dashboard` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### GpuStudio · [src/gui.rs:79](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L79)

`src_gui_navtab_gpustudio` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### WindowsKernel · [src/gui.rs:80](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L80)

`src_gui_navtab_windowskernel` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Power · [src/gui.rs:81](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L81)

`src_gui_navtab_power` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Network · [src/gui.rs:82](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L82)

`src_gui_navtab_network` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Services · [src/gui.rs:83](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L83)

`src_gui_navtab_services` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### System · [src/gui.rs:84](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L84)

`src_gui_navtab_system` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Maintenance · [src/gui.rs:85](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L85)

`src_gui_navtab_maintenance` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Experiments · [src/gui.rs:86](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L86)

`src_gui_navtab_experiments` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Details · [src/gui.rs:87](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L87)

`src_gui_navtab_details` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### Recovery · [src/gui.rs:88](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L88)

`src_gui_navtab_recovery` · группа 24

- ← case_of · NavTab · src/gui.rs L74

### WindowsPage · [src/gui.rs:92](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L92)

`src_gui_windowspage` · группа 47

- ← references · ExovanceGuiApp · src/gui.rs L266
- → case_of · Scheduler · src/gui.rs L93
- → case_of · Gaming · src/gui.rs L94
- → case_of · Security · src/gui.rs L95

### Scheduler · [src/gui.rs:93](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L93)

`src_gui_windowspage_scheduler` · группа 47

- ← case_of · WindowsPage · src/gui.rs L92

### Gaming · [src/gui.rs:94](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L94)

`src_gui_windowspage_gaming` · группа 47

- ← case_of · WindowsPage · src/gui.rs L92

### Security · [src/gui.rs:95](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L95)

`src_gui_windowspage_security` · группа 47

- ← case_of · WindowsPage · src/gui.rs L92

### StatusFilter · [src/gui.rs:99](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L99)

`src_gui_statusfilter` · группа 39

- ← references · ExovanceGuiApp · src/gui.rs L266
- → case_of · Unavailable · src/gui.rs L100
- → case_of · All · src/gui.rs L101
- → case_of · Applied · src/gui.rs L102
- → case_of · NotApplied · src/gui.rs L103
- → case_of · Drift · src/gui.rs L104

### Unavailable · [src/gui.rs:100](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L100)

`src_gui_statusfilter_unavailable` · группа 39

- ← case_of · StatusFilter · src/gui.rs L99

### All · [src/gui.rs:101](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L101)

`src_gui_statusfilter_all` · группа 39

- ← case_of · StatusFilter · src/gui.rs L99

### Applied · [src/gui.rs:102](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L102)

`src_gui_statusfilter_applied` · группа 39

- ← case_of · StatusFilter · src/gui.rs L99

### NotApplied · [src/gui.rs:103](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L103)

`src_gui_statusfilter_notapplied` · группа 39

- ← case_of · StatusFilter · src/gui.rs L99

### Drift · [src/gui.rs:104](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L104)

`src_gui_statusfilter_drift` · группа 39

- ← case_of · StatusFilter · src/gui.rs L99

### DashboardFilter · [src/gui.rs:108](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L108)

`src_gui_dashboardfilter` · группа 37

- ← references · ExovanceGuiApp · src/gui.rs L266
- → case_of · All · src/gui.rs L109
- → case_of · Changed · src/gui.rs L110
- → case_of · Unchanged · src/gui.rs L111
- → case_of · OnlyExovance · src/gui.rs L112
- → case_of · OnlyLlc · src/gui.rs L113

### All · [src/gui.rs:109](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L109)

`src_gui_dashboardfilter_all` · группа 37

- ← case_of · DashboardFilter · src/gui.rs L108

### Changed · [src/gui.rs:110](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L110)

`src_gui_dashboardfilter_changed` · группа 37

- ← case_of · DashboardFilter · src/gui.rs L108

### Unchanged · [src/gui.rs:111](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L111)

`src_gui_dashboardfilter_unchanged` · группа 37

- ← case_of · DashboardFilter · src/gui.rs L108

### OnlyExovance · [src/gui.rs:112](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L112)

`src_gui_dashboardfilter_onlyexovance` · группа 37

- ← case_of · DashboardFilter · src/gui.rs L108

### OnlyLlc · [src/gui.rs:113](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L113)

`src_gui_dashboardfilter_onlyllc` · группа 37

- ← case_of · DashboardFilter · src/gui.rs L108

### PowerSubTab · [src/gui.rs:117](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L117)

`src_gui_powersubtab` · группа 45

- ← references · ExovanceGuiApp · src/gui.rs L266
- → case_of · ProfilesAndAudit · src/gui.rs L118
- → case_of · FullSchemeManager · src/gui.rs L119
- → case_of · SchemeDiff · src/gui.rs L120

### ProfilesAndAudit · [src/gui.rs:118](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L118)

`src_gui_powersubtab_profilesandaudit` · группа 45

- ← case_of · PowerSubTab · src/gui.rs L117

### FullSchemeManager · [src/gui.rs:119](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L119)

`src_gui_powersubtab_fullschememanager` · группа 45

- ← case_of · PowerSubTab · src/gui.rs L117

### SchemeDiff · [src/gui.rs:120](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L120)

`src_gui_powersubtab_schemediff` · группа 45

- ← case_of · PowerSubTab · src/gui.rs L117

### PowerVisFilter · [src/gui.rs:124](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L124)

`src_gui_powervisfilter` · группа 46

- ← references · ExovanceGuiApp · src/gui.rs L266
- → case_of · All · src/gui.rs L125
- → case_of · HiddenOnly · src/gui.rs L126
- → case_of · VisibleOnly · src/gui.rs L127

### All · [src/gui.rs:125](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L125)

`src_gui_powervisfilter_all` · группа 46

- ← case_of · PowerVisFilter · src/gui.rs L124

### HiddenOnly · [src/gui.rs:126](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L126)

`src_gui_powervisfilter_hiddenonly` · группа 46

- ← case_of · PowerVisFilter · src/gui.rs L124

### VisibleOnly · [src/gui.rs:127](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L127)

`src_gui_powervisfilter_visibleonly` · группа 46

- ← case_of · PowerVisFilter · src/gui.rs L124

### ConsoleEntry · [src/gui.rs:131](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L131)

`src_gui_consoleentry` · группа 15

- → references · LogLevel · src/gui.rs L138
- ← references · WorkerEvent · src/gui.rs L247
- ← references · ExovanceGuiApp · src/gui.rs L266

### LogLevel · [src/gui.rs:138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L138)

`src_gui_loglevel` · группа 15

- ← references · ConsoleEntry · src/gui.rs L131
- ← references · WorkerEvent · src/gui.rs L247
- ← references · ExovanceGuiApp · src/gui.rs L266
- ← references · .render_toast() · src/gui.rs L2580
- ← references · log_color() · src/gui.rs L6818
- ← references · worker_log() · src/gui.rs L935
- ← references · worker_toast() · src/gui.rs L975
- → case_of · Info · src/gui.rs L139
- → case_of · Success · src/gui.rs L140
- → case_of · Warn · src/gui.rs L141
- → case_of · Error · src/gui.rs L142

### Info · [src/gui.rs:139](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L139)

`src_gui_loglevel_info` · группа 15

- ← case_of · LogLevel · src/gui.rs L138

### Success · [src/gui.rs:140](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L140)

`src_gui_loglevel_success` · группа 15

- ← case_of · LogLevel · src/gui.rs L138

### Warn · [src/gui.rs:141](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L141)

`src_gui_loglevel_warn` · группа 15

- ← case_of · LogLevel · src/gui.rs L138

### Error · [src/gui.rs:142](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L142)

`src_gui_loglevel_error` · группа 15

- ← case_of · LogLevel · src/gui.rs L138

### WorkerCommand · [src/gui.rs:145](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L145)

`src_gui_workercommand` · группа 9

- → references · RegEntrySpec · src/registry.rs L152
- → references · PowerProfileChoice · src/gui.rs L216
- → references · Uuid · внешний символ
- ← references · ExovanceGuiApp · src/gui.rs L266
- → references · NetworkMode · src/network.rs L47
- → references · BackupSnapshot · src/registry.rs L269
- ← references · worker_loop() · src/gui.rs L988
- → references · PcProfile · src/profile.rs L55
- ← references · .plan_details() · src/extra_pages.rs L4
- ← references · .confirmation_warning() · src/gui.rs L611
- ← references · .dispatch() · src/gui.rs L798
- ← references · .send() · src/gui.rs L677
- → case_of · Refresh · src/gui.rs L146
- → case_of · AcceptStartup · src/gui.rs L147
- → case_of · ApplyOps · src/gui.rs L148
- → case_of · ApplyGpu · src/gui.rs L152
- → case_of · ApplyNetwork · src/gui.rs L157
- → case_of · ActivatePowerProfile · src/gui.rs L161
- → case_of · SwitchPowerScheme · src/gui.rs L162
- → case_of · ApplyPowerBaseline · src/gui.rs L163
- → case_of · SetPowerIdleDisable · src/gui.rs L164
- → case_of · ComparePowerSchemes · src/gui.rs L168
- → case_of · LoadPowerTree · src/gui.rs L174
- → case_of · WritePowerSetting · src/gui.rs L175
- → case_of · DuplicatePowerScheme · src/gui.rs L184
- → case_of · RenamePowerScheme · src/gui.rs L185
- → case_of · DeletePowerScheme · src/gui.rs L189
- → case_of · ExportPowerScheme · src/gui.rs L190
- → case_of · ImportPowerScheme · src/gui.rs L194
- → case_of · UnhideAllPowerSettings · src/gui.rs L195
- → case_of · SetPowerSettingVisibility · src/gui.rs L196
- → case_of · RestoreBackup · src/gui.rs L202
- → case_of · ApplyMaxRefreshRate · src/gui.rs L203
- → case_of · LaunchTool · src/gui.rs L204
- → case_of · V5 · src/gui.rs L205
- → case_of · PowerBack · src/gui.rs L206
- → case_of · ConfirmedPower · src/gui.rs L207
- → case_of · ExportDiagnostics · src/gui.rs L208
- → case_of · SaveProfile · src/gui.rs L209
- → case_of · DeleteProfile · src/gui.rs L210
- → case_of · AcceptCurrentFingerprints · src/gui.rs L211
- → case_of · ResyncProfile · src/gui.rs L212
- → method · .read_only() · src/gui.rs L225
- → method · .elevated() · src/gui.rs L234
- → ?references · GpuTarget · src/gpu.rs L36
- → ?references · NetworkAdapter · src/network.rs L70
- → ?references · DisplaySnapshot · src/launchers.rs L320
- → ?references · StartupReport · src/startup.rs L16
- → ?references · NvidiaAudit · src/nvidia.rs L16
- → ?references · ProfileResyncPlan · src/profile.rs L138

### Refresh · [src/gui.rs:146](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L146)

`src_gui_workercommand_refresh` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### AcceptStartup · [src/gui.rs:147](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L147)

`src_gui_workercommand_acceptstartup` · группа 9

- ← references · .startup_card() · src/gui.rs L2599
- ← case_of · WorkerCommand · src/gui.rs L145

### ApplyOps · [src/gui.rs:148](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L148)

`src_gui_workercommand_applyops` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### ApplyGpu · [src/gui.rs:152](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L152)

`src_gui_workercommand_applygpu` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### ApplyNetwork · [src/gui.rs:157](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L157)

`src_gui_workercommand_applynetwork` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### ActivatePowerProfile · [src/gui.rs:161](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L161)

`src_gui_workercommand_activatepowerprofile` · группа 9

- ← references · .render_power() · src/gui.rs L4429
- ← references · .update() · src/gui.rs L2166
- ← case_of · WorkerCommand · src/gui.rs L145

### SwitchPowerScheme · [src/gui.rs:162](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L162)

`src_gui_workercommand_switchpowerscheme` · группа 9

- ← references · .render_power() · src/gui.rs L4429
- ← references · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← case_of · WorkerCommand · src/gui.rs L145

### ApplyPowerBaseline · [src/gui.rs:163](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L163)

`src_gui_workercommand_applypowerbaseline` · группа 9

- ← references · .render_power() · src/gui.rs L4429
- ← case_of · WorkerCommand · src/gui.rs L145

### SetPowerIdleDisable · [src/gui.rs:164](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L164)

`src_gui_workercommand_setpoweridledisable` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### ComparePowerSchemes · [src/gui.rs:168](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L168)

`src_gui_workercommand_comparepowerschemes` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### LoadPowerTree · [src/gui.rs:174](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L174)

`src_gui_workercommand_loadpowertree` · группа 9

- ← references · .render_power() · src/gui.rs L4429
- ← references · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← case_of · WorkerCommand · src/gui.rs L145

### WritePowerSetting · [src/gui.rs:175](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L175)

`src_gui_workercommand_writepowersetting` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### DuplicatePowerScheme · [src/gui.rs:184](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L184)

`src_gui_workercommand_duplicatepowerscheme` · группа 9

- ← references · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← case_of · WorkerCommand · src/gui.rs L145

### RenamePowerScheme · [src/gui.rs:185](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L185)

`src_gui_workercommand_renamepowerscheme` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### DeletePowerScheme · [src/gui.rs:189](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L189)

`src_gui_workercommand_deletepowerscheme` · группа 9

- ← references · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← case_of · WorkerCommand · src/gui.rs L145

### ExportPowerScheme · [src/gui.rs:190](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L190)

`src_gui_workercommand_exportpowerscheme` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### ImportPowerScheme · [src/gui.rs:194](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L194)

`src_gui_workercommand_importpowerscheme` · группа 9

- ← references · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← case_of · WorkerCommand · src/gui.rs L145

### UnhideAllPowerSettings · [src/gui.rs:195](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L195)

`src_gui_workercommand_unhideallpowersettings` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### SetPowerSettingVisibility · [src/gui.rs:196](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L196)

`src_gui_workercommand_setpowersettingvisibility` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### RestoreBackup · [src/gui.rs:202](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L202)

`src_gui_workercommand_restorebackup` · группа 9

- ← references · .render_recovery() · src/gui.rs L5791
- ← case_of · WorkerCommand · src/gui.rs L145

### ApplyMaxRefreshRate · [src/gui.rs:203](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L203)

`src_gui_workercommand_applymaxrefreshrate` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### LaunchTool · [src/gui.rs:204](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L204)

`src_gui_workercommand_launchtool` · группа 9

- ← references · .render_power() · src/gui.rs L4429
- ← case_of · WorkerCommand · src/gui.rs L145

### V5 · [src/gui.rs:205](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L205)

`src_gui_workercommand_v5` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### PowerBack · [src/gui.rs:206](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L206)

`src_gui_workercommand_powerback` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### ConfirmedPower · [src/gui.rs:207](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L207)

`src_gui_workercommand_confirmedpower` · группа 9

- ← references · .dispatch() · src/gui.rs L798
- ← case_of · WorkerCommand · src/gui.rs L145

### ExportDiagnostics · [src/gui.rs:208](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L208)

`src_gui_workercommand_exportdiagnostics` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### SaveProfile · [src/gui.rs:209](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L209)

`src_gui_workercommand_saveprofile` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### DeleteProfile · [src/gui.rs:210](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L210)

`src_gui_workercommand_deleteprofile` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### AcceptCurrentFingerprints · [src/gui.rs:211](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L211)

`src_gui_workercommand_acceptcurrentfingerprints` · группа 9

- ← case_of · WorkerCommand · src/gui.rs L145

### ResyncProfile · [src/gui.rs:212](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L212)

`src_gui_workercommand_resyncprofile` · группа 9

- ← references · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← case_of · WorkerCommand · src/gui.rs L145

### PowerProfileChoice · [src/gui.rs:216](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L216)

`src_gui_powerprofilechoice` · группа 38

- ← references · WorkerCommand · src/gui.rs L145
- → case_of · ExovanceV2 · src/gui.rs L217
- → case_of · Arsenza · src/gui.rs L218
- → case_of · LlcBalanced · src/gui.rs L219
- → case_of · FileBalanced · src/gui.rs L220
- → case_of · FileUltimate · src/gui.rs L221

### ExovanceV2 · [src/gui.rs:217](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L217)

`src_gui_powerprofilechoice_exovancev2` · группа 38

- ← case_of · PowerProfileChoice · src/gui.rs L216

### Arsenza · [src/gui.rs:218](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L218)

`src_gui_powerprofilechoice_arsenza` · группа 38

- ← case_of · PowerProfileChoice · src/gui.rs L216

### LlcBalanced · [src/gui.rs:219](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L219)

`src_gui_powerprofilechoice_llcbalanced` · группа 38

- ← case_of · PowerProfileChoice · src/gui.rs L216

### FileBalanced · [src/gui.rs:220](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L220)

`src_gui_powerprofilechoice_filebalanced` · группа 38

- ← case_of · PowerProfileChoice · src/gui.rs L216

### FileUltimate · [src/gui.rs:221](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L221)

`src_gui_powerprofilechoice_fileultimate` · группа 38

- ← case_of · PowerProfileChoice · src/gui.rs L216

### .read_only() · [src/gui.rs:225](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L225)

`src_gui_workercommand_read_only` · группа 9

- ← calls · .dispatch() · src/gui.rs L798
- ← calls · worker_loop() · src/gui.rs L988
- ← method · WorkerCommand · src/gui.rs L145

### .elevated() · [src/gui.rs:234](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L234)

`src_gui_workercommand_elevated` · группа 9

- ← calls · .dispatch() · src/gui.rs L798
- ← calls · worker_loop() · src/gui.rs L988
- ← method · WorkerCommand · src/gui.rs L145

### WorkerEvent · [src/gui.rs:247](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L247)

`src_gui_workerevent` · группа 15

- → references · Uuid · внешний символ
- → references · ConsoleEntry · src/gui.rs L131
- → references · LogLevel · src/gui.rs L138
- ← references · ExovanceGuiApp · src/gui.rs L266
- ← references · log_failures() · src/gui.rs L949
- ← references · worker_log() · src/gui.rs L935
- ← references · worker_loop() · src/gui.rs L988
- ← references · worker_toast() · src/gui.rs L975
- → references · FullPcSnapshot · src/inspector.rs L220
- → references · PcProfile · src/profile.rs L55
- → references · PowerSubgroupData · src/power_manager.rs L910
- → case_of · V5Undo · src/gui.rs L248
- → case_of · PowerUndo · src/gui.rs L249
- → case_of · Snapshot · src/gui.rs L250
- → case_of · Profile · src/gui.rs L251
- → case_of · Startup · src/gui.rs L252
- → case_of · PowerTree · src/gui.rs L253
- → case_of · PowerDiff · src/gui.rs L257
- → case_of · Log · src/gui.rs L258
- → case_of · Toast · src/gui.rs L259
- → case_of · Busy · src/gui.rs L263
- → ?references · NvidiaAudit · src/nvidia.rs L16
- → ?references · StartupReport · src/startup.rs L16

### V5Undo · [src/gui.rs:248](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L248)

`src_gui_workerevent_v5undo` · группа 15

- ← references · worker_loop() · src/gui.rs L988
- ← case_of · WorkerEvent · src/gui.rs L247

### PowerUndo · [src/gui.rs:249](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L249)

`src_gui_workerevent_powerundo` · группа 15

- ← references · worker_loop() · src/gui.rs L988
- ← case_of · WorkerEvent · src/gui.rs L247

### Snapshot · [src/gui.rs:250](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L250)

`src_gui_workerevent_snapshot` · группа 15

- ← references · worker_loop() · src/gui.rs L988
- ← case_of · WorkerEvent · src/gui.rs L247

### Profile · [src/gui.rs:251](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L251)

`src_gui_workerevent_profile` · группа 15

- ← references · worker_loop() · src/gui.rs L988
- ← case_of · WorkerEvent · src/gui.rs L247

### Startup · [src/gui.rs:252](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L252)

`src_gui_workerevent_startup` · группа 15

- ← references · worker_loop() · src/gui.rs L988
- ← case_of · WorkerEvent · src/gui.rs L247

### PowerTree · [src/gui.rs:253](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L253)

`src_gui_workerevent_powertree` · группа 15

- ← case_of · WorkerEvent · src/gui.rs L247

### PowerDiff · [src/gui.rs:257](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L257)

`src_gui_workerevent_powerdiff` · группа 15

- ← references · worker_loop() · src/gui.rs L988
- ← case_of · WorkerEvent · src/gui.rs L247

### Log · [src/gui.rs:258](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L258)

`src_gui_workerevent_log` · группа 15

- ← references · worker_log() · src/gui.rs L935
- ← case_of · WorkerEvent · src/gui.rs L247

### Toast · [src/gui.rs:259](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L259)

`src_gui_workerevent_toast` · группа 15

- ← case_of · WorkerEvent · src/gui.rs L247

### Busy · [src/gui.rs:263](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L263)

`src_gui_workerevent_busy` · группа 15

- ← references · worker_loop() · src/gui.rs L988
- ← case_of · WorkerEvent · src/gui.rs L247

### ExovanceGuiApp · [src/gui.rs:266](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L266)

`src_gui_exovanceguiapp` · группа 8

- → references · Uuid · внешний символ
- → references · WorkerCommand · src/gui.rs L145
- → references · NavTab · src/gui.rs L74
- → references · Sender · внешний символ
- → references · Receiver · внешний символ
- → references · DashboardFilter · src/gui.rs L108
- → references · StatusFilter · src/gui.rs L99
- → references · WindowsPage · src/gui.rs L92
- → references · NetworkMode · src/network.rs L47
- → references · PowerSubTab · src/gui.rs L117
- → references · PowerVisFilter · src/gui.rs L124
- → references · FullPcSnapshot · src/inspector.rs L220
- → references · PcProfile · src/profile.rs L55
- → references · ProfileDriftReport · src/profile.rs L96
- → references · WorkerEvent · src/gui.rs L247
- → references · ConsoleEntry · src/gui.rs L131
- → references · LogLevel · src/gui.rs L138
- → references · GpuKeyGroup · src/gpu.rs L520
- → references · PowerSubgroupData · src/power_manager.rs L910
- → references · BackupSnapshot · src/registry.rs L269
- → implements · App · внешний символ
- → method · .raw_input_hook() · src/gui.rs L2163
- → method · .update() · src/gui.rs L2166
- → method · .title_bar() · src/gui.rs L2368
- → method · .render_sidebar() · src/gui.rs L2414
- → method · .render_bottom_console() · src/gui.rs L2531
- → method · .render_toast() · src/gui.rs L2580
- → method · .startup_card() · src/gui.rs L2599
- → method · .render_dashboard() · src/gui.rs L2679
- → method · .render_profile_watchdog_banner() · src/gui.rs L3110
- → method · .render_subsystems_card() · src/gui.rs L3332
- → method · .matches_dash_filter() · src/gui.rs L3435
- → method · .render_matrix_row() · src/gui.rs L3451
- → method · .select_gpu() · src/gui.rs L3487
- → method · .render_gpu_studio() · src/gui.rs L3501
- → method · .render_gpu_table() · src/gui.rs L3846
- → method · .render_windows_kernel() · src/gui.rs L4058
- → method · .registry_action() · src/gui.rs L4159
- → method · .registry_details() · src/gui.rs L4179
- → method · .registry_rows() · src/gui.rs L4197
- → method · .render_clock_and_audio() · src/gui.rs L4204
- → method · .render_tweak_card() · src/gui.rs L4356
- → method · .render_power() · src/gui.rs L4429
- → method · .render_power_diff_tab() · src/gui.rs L4735
- → method · .render_rust_power_scheme_manager() · src/gui.rs L4803
- → method · .new() · src/gui.rs L513
- → method · .render_network() · src/gui.rs L5353
- → method · .render_services() · src/gui.rs L5627
- → method · .render_recovery() · src/gui.rs L5791
- → method · .t() · src/gui.rs L603
- → method · .confirmation_warning() · src/gui.rs L611
- → method · .send() · src/gui.rs L677
- → method · .dispatch() · src/gui.rs L798
- → method · .drain_events() · src/gui.rs L843
- → ?references · Review · src/demo_review.rs L47
- → ?references · NvidiaAudit · src/nvidia.rs L16
- → ?references · StartupReport · src/startup.rs L16

### run() · [src/gui.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L330)

`src_gui_run` · группа 15

- → calls · viewport() · src/demo_review.rs L27
- → calls · setup_fonts() · src/gui.rs L383
- → calls · setup_midnight_violet_theme() · src/gui.rs L442
- → calls · .new() · src/gui.rs L513
- ← calls · run() · src/main.rs L182

### semibold() · [src/gui.rs:379](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L379)

`src_gui_semibold` · группа 8

- ← calls · draw_progress_ring() · src/gui.rs L6191
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · .render_dashboard() · src/gui.rs L2679
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .render_gpu_table() · src/gui.rs L3846
- ← calls · .render_network() · src/gui.rs L5353
- ← calls · .render_power() · src/gui.rs L4429
- ← calls · .render_power_diff_tab() · src/gui.rs L4735
- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · .render_recovery() · src/gui.rs L5791
- ← calls · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← calls · .render_services() · src/gui.rs L5627
- ← calls · .render_sidebar() · src/gui.rs L2414
- ← calls · .render_subsystems_card() · src/gui.rs L3332
- ← calls · .render_tweak_card() · src/gui.rs L4356
- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · .startup_card() · src/gui.rs L2599
- ← calls · net_metric_card() · src/gui.rs L6649
- ← calls · overview_tile() · src/gui.rs L6319
- ← calls · pill_badge() · src/gui.rs L6611
- ← calls · render_audit_mini_table() · src/gui.rs L6706
- ← calls · render_driver_column() · src/gui.rs L6220
- ← calls · section_header() · src/gui.rs L6531
- ← calls · setup_fonts() · src/gui.rs L383
- → references · FontFamily · внешний символ
- ← ?calls · .home() · src/extra_pages.rs L99
- ← ?calls · action() · src/studio_pages.rs L254
- ← ?calls · .look() · src/studio_pages.rs L840
- ← ?calls · heading() · src/studio_pages.rs L195
- ← ?calls · row() · src/studio_pages.rs L205

### setup_fonts() · [src/gui.rs:383](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L383)

`src_gui_setup_fonts` · группа 15

- ← calls · run() · src/gui.rs L330
- → calls · semibold() · src/gui.rs L379
- → references · Context · внешний символ

### setup_midnight_violet_theme() · [src/gui.rs:442](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L442)

`src_gui_setup_midnight_violet_theme` · группа 15

- ← calls · run() · src/gui.rs L330
- → references · Context · внешний символ

### .new() · [src/gui.rs:513](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L513)

`src_gui_exovanceguiapp_new` · группа 15

- → calls · data_root() · src/host.rs L39
- → calls · worker_loop() · src/gui.rs L988
- → calls · .send() · src/gui.rs L677
- → calls · snapshot() · src/review_data.rs L3
- ← calls · run() · src/gui.rs L330
- → references · Context · внешний символ
- ← method · ExovanceGuiApp · src/gui.rs L266

### .t() · [src/gui.rs:603](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L603)

`src_gui_exovanceguiapp_t` · группа 8

- ← calls · .home() · src/extra_pages.rs L99
- ← calls · .confirmation_warning() · src/gui.rs L611
- ← calls · .dispatch() · src/gui.rs L798
- ← calls · .registry_details() · src/gui.rs L4179
- ← calls · .render_bottom_console() · src/gui.rs L2531
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · .render_dashboard() · src/gui.rs L2679
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .render_gpu_table() · src/gui.rs L3846
- ← calls · .render_matrix_row() · src/gui.rs L3451
- ← calls · .render_network() · src/gui.rs L5353
- ← calls · .render_power() · src/gui.rs L4429
- ← calls · .render_power_diff_tab() · src/gui.rs L4735
- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · .render_recovery() · src/gui.rs L5791
- ← calls · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← calls · .render_services() · src/gui.rs L5627
- ← calls · .render_sidebar() · src/gui.rs L2414
- ← calls · .render_subsystems_card() · src/gui.rs L3332
- ← calls · .render_tweak_card() · src/gui.rs L4356
- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · .send() · src/gui.rs L677
- ← calls · .startup_card() · src/gui.rs L2599
- ← calls · .update() · src/gui.rs L2166
- ← calls · .games() · src/studio_pages.rs L652
- ← calls · .hardware() · src/studio_pages.rs L336
- ← calls · .health_rows() · src/studio_pages.rs L918
- ← calls · .look() · src/studio_pages.rs L840
- ← method · ExovanceGuiApp · src/gui.rs L266

### .confirmation_warning() · [src/gui.rs:611](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L611)

`src_gui_exovanceguiapp_confirmation_warning` · группа 8

- → calls · .t() · src/gui.rs L603
- ← calls · .update() · src/gui.rs L2166
- → references · WorkerCommand · src/gui.rs L145
- ← method · ExovanceGuiApp · src/gui.rs L266

### .send() · [src/gui.rs:677](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L677)

`src_gui_exovanceguiapp_send` · группа 8

- ← calls · .dispatch() · src/gui.rs L798
- ← calls · .new() · src/gui.rs L513
- ← calls · .registry_action() · src/gui.rs L4159
- ← calls · .render_dashboard() · src/gui.rs L2679
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .render_network() · src/gui.rs L5353
- ← calls · .render_power() · src/gui.rs L4429
- ← calls · .render_power_diff_tab() · src/gui.rs L4735
- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · .render_recovery() · src/gui.rs L5791
- ← calls · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← calls · .render_services() · src/gui.rs L5627
- → calls · .t() · src/gui.rs L603
- ← calls · .startup_card() · src/gui.rs L2599
- ← calls · .update() · src/gui.rs L2166
- ← calls · worker_log() · src/gui.rs L935
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · worker_toast() · src/gui.rs L975
- → references · WorkerCommand · src/gui.rs L145
- ← method · ExovanceGuiApp · src/gui.rs L266

### .dispatch() · [src/gui.rs:798](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L798)

`src_gui_exovanceguiapp_dispatch` · группа 9

- → calls · .read_only() · src/gui.rs L225
- → calls · .elevated() · src/gui.rs L234
- → calls · is_admin() · src/host.rs L79
- → calls · relaunch_as_admin() · src/host.rs L137
- → calls · .send() · src/gui.rs L677
- → calls · .t() · src/gui.rs L603
- ← calls · .update() · src/gui.rs L2166
- → references · ConfirmedPower · src/gui.rs L207
- → references · WorkerCommand · src/gui.rs L145
- ← method · ExovanceGuiApp · src/gui.rs L266

### .drain_events() · [src/gui.rs:843](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L843)

`src_gui_exovanceguiapp_drain_events` · группа 8

- → calls · evaluate_drift() · src/profile.rs L373
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266

### worker_log() · [src/gui.rs:935](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L935)

`src_gui_worker_log` · группа 15

- ← calls · log_failures() · src/gui.rs L949
- → calls · .send() · src/gui.rs L677
- ← calls · worker_loop() · src/gui.rs L988
- → references · Log · src/gui.rs L258
- → references · WorkerEvent · src/gui.rs L247
- → references · Sender · внешний символ
- → references · LogLevel · src/gui.rs L138
- → references · Context · внешний символ

### log_failures() · [src/gui.rs:949](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L949)

`src_gui_log_failures` · группа 15

- → calls · worker_log() · src/gui.rs L935
- ← calls · worker_loop() · src/gui.rs L988
- → references · WorkerEvent · src/gui.rs L247
- → references · Journal · src/journal.rs L9
- → references · Sender · внешний символ
- → references · Context · внешний символ
- → ?references · ApplyReport · src/registry.rs L233

### worker_toast() · [src/gui.rs:975](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L975)

`src_gui_worker_toast` · группа 15

- ← calls · worker_loop() · src/gui.rs L988
- → calls · .send() · src/gui.rs L677
- → references · WorkerEvent · src/gui.rs L247
- → references · Sender · внешний символ
- → references · LogLevel · src/gui.rs L138
- → references · Context · внешний символ

### worker_loop() · [src/gui.rs:988](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L988)

`src_gui_worker_loop` · группа 15

- ← calls · .new() · src/gui.rs L513
- → calls · collect_live_snapshot() · src/inspector.rs L565
- → calls · .send() · src/gui.rs L677
- → calls · scan() · src/startup.rs L141
- → calls · load_profile() · src/profile.rs L148
- → calls · worker_log() · src/gui.rs L935
- → calls · .read_only() · src/gui.rs L225
- → calls · .elevated() · src/gui.rs L234
- → calls · is_admin() · src/host.rs L79
- → calls · worker_toast() · src/gui.rs L975
- → calls · export_scheme_pow() · src/power_manager.rs L991
- → calls · discover_gpu_targets() · src/gpu.rs L428
- → calls · accept() · src/startup.rs L147
- → calls · apply_with_backup() · src/registry.rs L346
- → calls · log_failures() · src/gui.rs L949
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- → calls · moderation_change_is_valid() · src/network.rs L491
- → calls · active() · src/power.rs L150
- → calls · source_file() · src/power.rs L457
- → calls · activate() · src/power.rs L416
- → calls · activate_llc_balanced() · src/power.rs L263
- → calls · switch_back() · src/power.rs L389
- → calls · apply_esports_baseline() · src/power_manager.rs L425
- → calls · set_idle_policy() · src/power_manager.rs L396
- → calls · compare_schemes_diff() · src/power_manager.rs L266
- → calls · load_full_scheme_tree() · src/power_manager.rs L918
- → calls · duplicate_scheme() · src/power_manager.rs L955
- → calls · rename_scheme() · src/power_manager.rs L966
- → calls · delete_scheme() · src/power_manager.rs L980
- → calls · open_folder() · src/host.rs L239
- → calls · import_scheme_pow() · src/power_manager.rs L1014
- → calls · unhide_all_power_settings() · src/power_manager.rs L501
- → calls · format_apply_summary() · src/registry.rs L657
- → calls · set_setting_visibility() · src/power_manager.rs L1028
- → calls · restore_snapshot() · src/registry.rs L541
- → calls · apply_highest_refresh_rate() · src/launchers.rs L411
- → calls · bail_read_only() · src/gui.rs L2158
- → calls · launch_tool_by_id() · src/launchers.rs L343
- → calls · collect() · src/diagnostics.rs L103
- → calls · save_new() · src/diagnostics.rs L296
- → calls · capture_profile_from_snapshot() · src/profile.rs L250
- → calls · save_profile() · src/profile.rs L158
- → calls · delete_profile() · src/profile.rs L171
- → calls · refresh_profile_fingerprints() · src/profile.rs L344
- → calls · build_resync_plan() · src/profile.rs L377
- → calls · evaluate_drift() · src/profile.rs L373
- → references · Startup · src/gui.rs L252
- → references · V5Undo · src/gui.rs L248
- → references · Profile · src/gui.rs L251
- → references · Snapshot · src/gui.rs L250
- → references · Busy · src/gui.rs L263
- → references · PowerUndo · src/gui.rs L249
- → references · PowerDiff · src/gui.rs L257
- → references · WorkerCommand · src/gui.rs L145
- → references · WorkerEvent · src/gui.rs L247
- → references · Receiver · внешний символ
- → references · Sender · внешний символ
- → references · Context · внешний символ

### bail_read_only() · [src/gui.rs:2158](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2158)

`src_gui_bail_read_only` · группа 15

- ← calls · worker_loop() · src/gui.rs L988

### .raw_input_hook() · [src/gui.rs:2163](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2163)

`src_gui_exovanceguiapp_raw_input_hook` · группа 30

- → calls · .review_input() · src/demo_review.rs L176
- → references · Context · внешний символ
- → references · RawInput · внешний символ
- ← method · ExovanceGuiApp · src/gui.rs L266

### .update() · [src/gui.rs:2166](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2166)

`src_gui_exovanceguiapp_update` · группа 8

- → calls · .drain_events() · src/gui.rs L843
- → calls · .review_frame() · src/demo_review.rs L222
- → calls · .send() · src/gui.rs L677
- → calls · .t() · src/gui.rs L603
- → calls · .confirmation_warning() · src/gui.rs L611
- → calls · .plan_details() · src/extra_pages.rs L4
- → calls · .dispatch() · src/gui.rs L798
- → calls · .render_bottom_console() · src/gui.rs L2531
- → calls · .render_sidebar() · src/gui.rs L2414
- → calls · ambience() · src/gui.rs L6414
- → calls · .title_bar() · src/gui.rs L2368
- → calls · .render_toast() · src/gui.rs L2580
- → calls · card_frame() · src/gui.rs L6397
- → calls · .hardware() · src/studio_pages.rs L336
- → calls · .games() · src/studio_pages.rs L652
- → calls · .look() · src/studio_pages.rs L840
- → calls · .home() · src/extra_pages.rs L99
- → calls · .render_dashboard() · src/gui.rs L2679
- → calls · .render_gpu_studio() · src/gui.rs L3501
- → calls · .render_windows_kernel() · src/gui.rs L4058
- → calls · .render_power() · src/gui.rs L4429
- → calls · .render_network() · src/gui.rs L5353
- → calls · .render_services() · src/gui.rs L5627
- → calls · .system_page() · src/extra_pages.rs L191
- → calls · .maintenance() · src/extra_pages.rs L318
- → calls · .experiments() · src/extra_pages.rs L368
- → calls · .render_recovery() · src/gui.rs L5791
- → calls · .review_end() · src/demo_review.rs L237
- → references · ActivatePowerProfile · src/gui.rs L161
- → references · Frame · внешний символ
- → references · Context · внешний символ
- ← method · ExovanceGuiApp · src/gui.rs L266

### .title_bar() · [src/gui.rs:2368](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2368)

`src_gui_exovanceguiapp_title_bar` · группа 8

- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_sidebar() · [src/gui.rs:2414](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2414)

`src_gui_exovanceguiapp_render_sidebar` · группа 42

- → calls · ambience() · src/gui.rs L6414
- → calls · draw_exovance_emblem() · src/gui.rs L5959
- → calls · .t() · src/gui.rs L603
- → calls · draw_nav_icon() · src/gui.rs L6088
- → calls · semibold() · src/gui.rs L379
- → calls · is_admin() · src/host.rs L79
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_bottom_console() · [src/gui.rs:2531](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2531)

`src_gui_exovanceguiapp_render_bottom_console` · группа 8

- → calls · .t() · src/gui.rs L603
- → calls · short_line() · src/gui.rs L6304
- → calls · log_color() · src/gui.rs L6818
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_toast() · [src/gui.rs:2580](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2580)

`src_gui_exovanceguiapp_render_toast` · группа 7

- → calls · log_color() · src/gui.rs L6818
- ← calls · .update() · src/gui.rs L2166
- → references · LogLevel · src/gui.rs L138
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .startup_card() · [src/gui.rs:2599](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2599)

`src_gui_exovanceguiapp_startup_card` · группа 8

- ← calls · .home() · src/extra_pages.rs L99
- ← calls · .maintenance() · src/extra_pages.rs L318
- ← calls · .render_dashboard() · src/gui.rs L2679
- → calls · card_frame() · src/gui.rs L6397
- → calls · draw_nav_icon() · src/gui.rs L6088
- → calls · .t() · src/gui.rs L603
- → calls · semibold() · src/gui.rs L379
- → calls · pill_badge() · src/gui.rs L6611
- → calls · .send() · src/gui.rs L677
- → references · AcceptStartup · src/gui.rs L147
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_dashboard() · [src/gui.rs:2679](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2679)

`src_gui_exovanceguiapp_render_dashboard` · группа 8

- → calls · .t() · src/gui.rs L603
- → calls · draw_progress_ring() · src/gui.rs L6191
- → calls · semibold() · src/gui.rs L379
- → calls · .send() · src/gui.rs L677
- → calls · draw_ribbon() · src/gui.rs L6444
- → calls · card_alt_frame() · src/gui.rs L6405
- → calls · pill_badge() · src/gui.rs L6611
- → calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- → calls · .startup_card() · src/gui.rs L2599
- → calls · overview_tile() · src/gui.rs L6319
- → calls · .select_gpu() · src/gui.rs L3487
- → calls · .render_subsystems_card() · src/gui.rs L3332
- → calls · card_frame() · src/gui.rs L6397
- → calls · .matches_dash_filter() · src/gui.rs L3435
- → calls · .render_matrix_row() · src/gui.rs L3451
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244
- → ?calls · stack_hint() · src/gui.rs L6292

### .render_profile_watchdog_banner() · [src/gui.rs:3110](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3110)

`src_gui_exovanceguiapp_render_profile_watchdog_banner` · группа 8

- ← calls · .render_dashboard() · src/gui.rs L2679
- → calls · accent_card() · src/gui.rs L6368
- → calls · pill_badge() · src/gui.rs L6611
- → calls · .t() · src/gui.rs L603
- → calls · .send() · src/gui.rs L677
- → calls · semibold() · src/gui.rs L379
- → calls · build_resync_plan() · src/profile.rs L377
- → calls · card_alt_frame() · src/gui.rs L6405
- → calls · card_frame() · src/gui.rs L6397
- → calls · draw_nav_icon() · src/gui.rs L6088
- → references · ResyncProfile · src/gui.rs L212
- → references · FullPcSnapshot · src/inspector.rs L220
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_subsystems_card() · [src/gui.rs:3332](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3332)

`src_gui_exovanceguiapp_render_subsystems_card` · группа 8

- ← calls · .render_dashboard() · src/gui.rs L2679
- → calls · card_frame() · src/gui.rs L6397
- → calls · .t() · src/gui.rs L603
- → calls · semibold() · src/gui.rs L379
- → calls · pill_badge() · src/gui.rs L6611
- → calls · responsive_columns() · src/gui.rs L6272
- → calls · render_driver_column() · src/gui.rs L6220
- → references · FullPcSnapshot · src/inspector.rs L220
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .matches_dash_filter() · [src/gui.rs:3435](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3435)

`src_gui_exovanceguiapp_matches_dash_filter` · группа 8

- ← calls · .render_dashboard() · src/gui.rs L2679
- → references · TweakOrigin · src/inspector.rs L21
- ← method · ExovanceGuiApp · src/gui.rs L266

### .render_matrix_row() · [src/gui.rs:3451](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3451)

`src_gui_exovanceguiapp_render_matrix_row` · группа 8

- ← calls · .render_dashboard() · src/gui.rs L2679
- → calls · pill_badge() · src/gui.rs L6611
- → calls · short_line() · src/gui.rs L6304
- → calls · origin_badge() · src/gui.rs L6640
- → calls · .t() · src/gui.rs L603
- → references · TweakOrigin · src/inspector.rs L21
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .select_gpu() · [src/gui.rs:3487](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3487)

`src_gui_exovanceguiapp_select_gpu` · группа 8

- ← calls · .render_dashboard() · src/gui.rs L2679
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .hardware() · src/studio_pages.rs L336
- → references · FullPcSnapshot · src/inspector.rs L220
- ← method · ExovanceGuiApp · src/gui.rs L266

### .render_gpu_studio() · [src/gui.rs:3501](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3501)

`src_gui_exovanceguiapp_render_gpu_studio` · группа 8

- → calls · section_header() · src/gui.rs L6531
- → calls · .t() · src/gui.rs L603
- → calls · card_frame() · src/gui.rs L6397
- → calls · .select_gpu() · src/gui.rs L3487
- → calls · draw_hw_icon() · src/gui.rs L5994
- → calls · semibold() · src/gui.rs L379
- → calls · pill_badge() · src/gui.rs L6611
- → calls · .send() · src/gui.rs L677
- → calls · hags_enable_ops() · src/tweaks.rs L229
- → calls · hags_disable_ops() · src/tweaks.rs L239
- → calls · classify_gpu_key() · src/gpu.rs L567
- → calls · build_gpu_ops_selected() · src/gpu.rs L744
- → calls · .render_gpu_table() · src/gui.rs L3846
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_gpu_table() · [src/gui.rs:3846](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3846)

`src_gui_exovanceguiapp_render_gpu_table` · группа 8

- ← calls · .render_gpu_studio() · src/gui.rs L3501
- → calls · card_alt_frame() · src/gui.rs L6405
- → calls · render_diff_badge() · src/gui.rs L6689
- → calls · gpu_key_description() · src/gpu.rs L654
- → calls · semibold() · src/gui.rs L379
- → calls · .t() · src/gui.rs L603
- → calls · classify_gpu_key() · src/gpu.rs L567
- → references · GpuVendor · src/gpu.rs L21
- → references · RegEntryAudit · src/registry.rs L65
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_windows_kernel() · [src/gui.rs:4058](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4058)

`src_gui_exovanceguiapp_render_windows_kernel` · группа 8

- → calls · section_header() · src/gui.rs L6531
- → calls · .t() · src/gui.rs L603
- → calls · .render_clock_and_audio() · src/gui.rs L4204
- → calls · card_frame() · src/gui.rs L6397
- → calls · semibold() · src/gui.rs L379
- → calls · decode_win32_priority_separation() · src/inspector.rs L399
- → calls · .registry_action() · src/gui.rs L4159
- → calls · win32_priority_separation_ops() · src/tweaks.rs L249
- → calls · .render_tweak_card() · src/gui.rs L4356
- → calls · fso_disable_ops() · src/tweaks.rs L126
- → calls · fso_enable_ops() · src/tweaks.rs L139
- → calls · game_bar_disable_ops() · src/tweaks.rs L200
- → calls · game_bar_enable_ops() · src/tweaks.rs L204
- → calls · game_mode_disable_ops() · src/tweaks.rs L221
- → calls · game_mode_enable_ops() · src/tweaks.rs L225
- → calls · mouse_acceleration_disable_ops() · src/tweaks.rs L410
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .registry_action() · [src/gui.rs:4159](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4159)

`src_gui_exovanceguiapp_registry_action` · группа 8

- → calls · .send() · src/gui.rs L677
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · .render_tweak_card() · src/gui.rs L4356
- ← calls · .render_windows_kernel() · src/gui.rs L4058
- → references · RegEntrySpec · src/registry.rs L152
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .registry_details() · [src/gui.rs:4179](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4179)

`src_gui_exovanceguiapp_registry_details` · группа 8

- → calls · .t() · src/gui.rs L603
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · .render_tweak_card() · src/gui.rs L4356
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .registry_rows() · [src/gui.rs:4197](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4197)

`src_gui_exovanceguiapp_registry_rows` · группа 8

- → calls · render_audit_mini_table() · src/gui.rs L6706
- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · .render_tweak_card() · src/gui.rs L4356
- → references · RegEntryAudit · src/registry.rs L65
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_clock_and_audio() · [src/gui.rs:4204](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4204)

`src_gui_exovanceguiapp_render_clock_and_audio` · группа 8

- → calls · card_frame() · src/gui.rs L6397
- → calls · .t() · src/gui.rs L603
- → calls · semibold() · src/gui.rs L379
- → calls · pill_badge() · src/gui.rs L6611
- → calls · .registry_action() · src/gui.rs L4159
- → calls · clock_interrupts_core0_ops() · src/tweaks.rs L259
- → calls · .registry_details() · src/gui.rs L4179
- → calls · .registry_rows() · src/gui.rs L4197
- → calls · mmcss_enable_ops() · src/tweaks.rs L296
- → calls · mmcss_disable_ops() · src/tweaks.rs L306
- → calls · mmcss_optimize_ops() · src/tweaks.rs L316
- → calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381
- → calls · card_alt_frame() · src/gui.rs L6405
- → calls · summarize_audit() · src/registry.rs L129
- ← calls · .render_windows_kernel() · src/gui.rs L4058
- → references · FullPcSnapshot · src/inspector.rs L220
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_tweak_card() · [src/gui.rs:4356](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4356)

`src_gui_exovanceguiapp_render_tweak_card` · группа 8

- → calls · card_frame() · src/gui.rs L6397
- → calls · semibold() · src/gui.rs L379
- → calls · pill_badge() · src/gui.rs L6611
- → calls · .t() · src/gui.rs L603
- → calls · .registry_action() · src/gui.rs L4159
- → calls · .registry_details() · src/gui.rs L4179
- → calls · .registry_rows() · src/gui.rs L4197
- ← calls · .render_windows_kernel() · src/gui.rs L4058
- → references · RegEntrySpec · src/registry.rs L152
- → references · FullPcSnapshot · src/inspector.rs L220
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_power() · [src/gui.rs:4429](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4429)

`src_gui_exovanceguiapp_render_power` · группа 9

- → calls · section_header() · src/gui.rs L6531
- → calls · .t() · src/gui.rs L603
- → calls · .send() · src/gui.rs L677
- → calls · .render_rust_power_scheme_manager() · src/gui.rs L4803
- → calls · .render_power_diff_tab() · src/gui.rs L4735
- → calls · card_frame() · src/gui.rs L6397
- → calls · semibold() · src/gui.rs L379
- → calls · pill_badge() · src/gui.rs L6611
- ← calls · .update() · src/gui.rs L2166
- → references · LoadPowerTree · src/gui.rs L174
- → references · ActivatePowerProfile · src/gui.rs L161
- → references · LaunchTool · src/gui.rs L204
- → references · SwitchPowerScheme · src/gui.rs L162
- → references · ApplyPowerBaseline · src/gui.rs L163
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_power_diff_tab() · [src/gui.rs:4735](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4735)

`src_gui_exovanceguiapp_render_power_diff_tab` · группа 8

- ← calls · .render_power() · src/gui.rs L4429
- → calls · card_frame() · src/gui.rs L6397
- → calls · .t() · src/gui.rs L603
- → calls · semibold() · src/gui.rs L379
- → calls · .send() · src/gui.rs L677
- → references · FullPcSnapshot · src/inspector.rs L220
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_rust_power_scheme_manager() · [src/gui.rs:4803](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4803)

`src_gui_exovanceguiapp_render_rust_power_scheme_manager` · группа 9

- ← calls · .render_power() · src/gui.rs L4429
- → calls · card_frame() · src/gui.rs L6397
- → calls · .t() · src/gui.rs L603
- → calls · .send() · src/gui.rs L677
- → calls · accent_card() · src/gui.rs L6368
- → calls · semibold() · src/gui.rs L379
- → calls · pill_badge() · src/gui.rs L6611
- → calls · render_power_value_editor() · src/gui.rs L6772
- → references · LoadPowerTree · src/gui.rs L174
- → references · SwitchPowerScheme · src/gui.rs L162
- → references · DuplicatePowerScheme · src/gui.rs L184
- → references · DeletePowerScheme · src/gui.rs L189
- → references · ImportPowerScheme · src/gui.rs L194
- → references · FullPcSnapshot · src/inspector.rs L220
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_network() · [src/gui.rs:5353](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5353)

`src_gui_exovanceguiapp_render_network` · группа 8

- → calls · section_header() · src/gui.rs L6531
- → calls · .t() · src/gui.rs L603
- → calls · card_frame() · src/gui.rs L6397
- → calls · draw_hw_icon() · src/gui.rs L5994
- → calls · semibold() · src/gui.rs L379
- → calls · pill_badge() · src/gui.rs L6611
- → calls · stack_hint() · src/gui.rs L6292
- → calls · responsive_columns() · src/gui.rs L6272
- → calls · net_metric_card() · src/gui.rs L6649
- → calls · .send() · src/gui.rs L677
- → calls · render_audit_mini_table() · src/gui.rs L6706
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_services() · [src/gui.rs:5627](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5627)

`src_gui_exovanceguiapp_render_services` · группа 8

- → calls · section_header() · src/gui.rs L6531
- → calls · .t() · src/gui.rs L603
- → calls · card_frame() · src/gui.rs L6397
- → calls · semibold() · src/gui.rs L379
- → calls · services_safe_disable_ops() · src/tweaks.rs L273
- → calls · services_full_disable_ops() · src/tweaks.rs L280
- → calls · services_restore_defaults_ops() · src/tweaks.rs L287
- → calls · .send() · src/gui.rs L677
- → calls · pill_badge() · src/gui.rs L6611
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### .render_recovery() · [src/gui.rs:5791](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5791)

`src_gui_exovanceguiapp_render_recovery` · группа 8

- → calls · section_header() · src/gui.rs L6531
- → calls · .t() · src/gui.rs L603
- → calls · card_frame() · src/gui.rs L6397
- → calls · responsive_columns() · src/gui.rs L6272
- → calls · semibold() · src/gui.rs L379
- → calls · read_backup_snapshot() · src/registry.rs L522
- → calls · .send() · src/gui.rs L677
- ← calls · .update() · src/gui.rs L2166
- → references · RestoreBackup · src/gui.rs L202
- ← method · ExovanceGuiApp · src/gui.rs L266
- → ?references · Ui · src/ui.rs L244

### draw_exovance_emblem() · [src/gui.rs:5959](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5959)

`src_gui_draw_exovance_emblem` · группа 42

- ← calls · .render_sidebar() · src/gui.rs L2414
- → ?references · Ui · src/ui.rs L244
- ← ?calls · .look() · src/studio_pages.rs L840

### HwIcon · [src/gui.rs:5987](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5987)

`src_gui_hwicon` · группа 7

- ← references · OverviewTile · src/gui.rs L6309
- ← references · draw_hw_icon() · src/gui.rs L5994
- → case_of · Cpu · src/gui.rs L5988
- → case_of · Gpu · src/gui.rs L5989
- → case_of · Network · src/gui.rs L5990
- → case_of · Power · src/gui.rs L5991

### Cpu · [src/gui.rs:5988](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5988)

`src_gui_hwicon_cpu` · группа 7

- ← case_of · HwIcon · src/gui.rs L5987

### Gpu · [src/gui.rs:5989](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5989)

`src_gui_hwicon_gpu` · группа 7

- ← case_of · HwIcon · src/gui.rs L5987

### Network · [src/gui.rs:5990](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5990)

`src_gui_hwicon_network` · группа 7

- ← case_of · HwIcon · src/gui.rs L5987

### Power · [src/gui.rs:5991](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5991)

`src_gui_hwicon_power` · группа 7

- ← case_of · HwIcon · src/gui.rs L5987

### draw_hw_icon() · [src/gui.rs:5994](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5994)

`src_gui_draw_hw_icon` · группа 7

- ← calls · draw_nav_icon() · src/gui.rs L6088
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .render_network() · src/gui.rs L5353
- ← calls · overview_tile() · src/gui.rs L6319
- → references · HwIcon · src/gui.rs L5987
- → references · Color32 · внешний символ
- → ?references · Ui · src/ui.rs L244

### draw_nav_icon() · [src/gui.rs:6088](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6088)

`src_gui_draw_nav_icon` · группа 42

- → calls · nav_symbol() · src/studio_pages.rs L171
- → calls · draw_hw_icon() · src/gui.rs L5994
- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · .render_sidebar() · src/gui.rs L2414
- ← calls · .startup_card() · src/gui.rs L2599
- ← calls · section_header() · src/gui.rs L6531
- → references · NavTab · src/gui.rs L74
- → references · Color32 · внешний символ
- → ?references · Ui · src/ui.rs L244

### draw_progress_ring() · [src/gui.rs:6191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6191)

`src_gui_draw_progress_ring` · группа 7

- → calls · semibold() · src/gui.rs L379
- ← calls · .render_dashboard() · src/gui.rs L2679
- → references · Color32 · внешний символ
- → ?references · Ui · src/ui.rs L244

### render_driver_column() · [src/gui.rs:6220](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6220)

`src_gui_render_driver_column` · группа 8

- ← calls · .render_subsystems_card() · src/gui.rs L3332
- → calls · card_alt_frame() · src/gui.rs L6405
- → calls · semibold() · src/gui.rs L379
- → references · Color32 · внешний символ
- → ?references · SystemDriverEntry · src/inspector.rs L120
- → ?references · Ui · src/ui.rs L244

### responsive_columns() · [src/gui.rs:6272](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6272)

`src_gui_responsive_columns` · группа 8

- ← calls · .render_network() · src/gui.rs L5353
- ← calls · .render_recovery() · src/gui.rs L5791
- ← calls · .render_subsystems_card() · src/gui.rs L3332
- → ?references · Ui · src/ui.rs L244

### stack_hint() · [src/gui.rs:6292](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6292)

`src_gui_stack_hint` · группа 7

- ← calls · .render_network() · src/gui.rs L5353
- → ?references · DriverStack · src/network.rs L30
- ← ?calls · .render_dashboard() · src/gui.rs L2679

### short_line() · [src/gui.rs:6304](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6304)

`src_gui_short_line` · группа 8

- ← calls · .render_bottom_console() · src/gui.rs L2531
- ← calls · .render_matrix_row() · src/gui.rs L3451
- ← calls · overview_tile() · src/gui.rs L6319
- → references · Color32 · внешний символ
- → ?references · Ui · src/ui.rs L244

### OverviewTile · [src/gui.rs:6309](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6309)

`src_gui_overviewtile` · группа 7

- → references · HwIcon · src/gui.rs L5987
- → references · Color32 · внешний символ
- → references · NavTab · src/gui.rs L74
- ← references · overview_tile() · src/gui.rs L6319

### overview_tile() · [src/gui.rs:6319](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6319)

`src_gui_overview_tile` · группа 7

- ← calls · .render_dashboard() · src/gui.rs L2679
- → calls · card_frame() · src/gui.rs L6397
- → calls · draw_hw_icon() · src/gui.rs L5994
- → calls · semibold() · src/gui.rs L379
- → calls · short_line() · src/gui.rs L6304
- → references · OverviewTile · src/gui.rs L6309
- → ?references · Ui · src/ui.rs L244

### accent_card() · [src/gui.rs:6368](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6368)

`src_gui_accent_card` · группа 9

- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · .render_rust_power_scheme_manager() · src/gui.rs L4803
- → references · Color32 · внешний символ
- → ?references · Ui · src/ui.rs L244

### card_frame() · [src/gui.rs:6397](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6397)

`src_gui_card_frame` · группа 8

- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · .render_dashboard() · src/gui.rs L2679
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .render_network() · src/gui.rs L5353
- ← calls · .render_power() · src/gui.rs L4429
- ← calls · .render_power_diff_tab() · src/gui.rs L4735
- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · .render_recovery() · src/gui.rs L5791
- ← calls · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← calls · .render_services() · src/gui.rs L5627
- ← calls · .render_subsystems_card() · src/gui.rs L3332
- ← calls · .render_tweak_card() · src/gui.rs L4356
- ← calls · .render_windows_kernel() · src/gui.rs L4058
- ← calls · .startup_card() · src/gui.rs L2599
- ← calls · .update() · src/gui.rs L2166
- ← calls · overview_tile() · src/gui.rs L6319
- → references · Frame · внешний символ

### card_alt_frame() · [src/gui.rs:6405](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6405)

`src_gui_card_alt_frame` · группа 8

- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · .render_dashboard() · src/gui.rs L2679
- ← calls · .render_gpu_table() · src/gui.rs L3846
- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · net_metric_card() · src/gui.rs L6649
- ← calls · render_driver_column() · src/gui.rs L6220
- → references · Frame · внешний символ

### ambience() · [src/gui.rs:6414](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6414)

`src_gui_ambience` · группа 42

- ← calls · .render_sidebar() · src/gui.rs L2414
- ← calls · .update() · src/gui.rs L2166
- → references · Rect · внешний символ
- → ?references · Ui · src/ui.rs L244

### draw_ribbon() · [src/gui.rs:6444](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6444)

`src_gui_draw_ribbon` · группа 17

- ← calls · .render_dashboard() · src/gui.rs L2679
- ← calls · section_header() · src/gui.rs L6531
- → references · ShapeIdx · внешний символ
- → references · Color32 · внешний символ
- → references · Rect · внешний символ
- → ?references · Ui · src/ui.rs L244
- ← ?calls · .home() · src/extra_pages.rs L99
- ← ?calls · .look() · src/studio_pages.rs L840

### section_header() · [src/gui.rs:6531](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6531)

`src_gui_section_header` · группа 17

- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .render_network() · src/gui.rs L5353
- ← calls · .render_power() · src/gui.rs L4429
- ← calls · .render_recovery() · src/gui.rs L5791
- ← calls · .render_services() · src/gui.rs L5627
- ← calls · .render_windows_kernel() · src/gui.rs L4058
- → calls · draw_nav_icon() · src/gui.rs L6088
- → calls · semibold() · src/gui.rs L379
- → calls · draw_ribbon() · src/gui.rs L6444
- → references · NavTab · src/gui.rs L74
- → ?references · Ui · src/ui.rs L244
- ← ?calls · .experiments() · src/extra_pages.rs L368
- ← ?calls · .maintenance() · src/extra_pages.rs L318
- ← ?calls · .system_page() · src/extra_pages.rs L191
- ← ?calls · .games() · src/studio_pages.rs L652
- ← ?calls · .hardware() · src/studio_pages.rs L336
- ← ?calls · .look() · src/studio_pages.rs L840

### pill_badge() · [src/gui.rs:6611](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6611)

`src_gui_pill_badge` · группа 8

- ← calls · .render_clock_and_audio() · src/gui.rs L4204
- ← calls · .render_dashboard() · src/gui.rs L2679
- ← calls · .render_gpu_studio() · src/gui.rs L3501
- ← calls · .render_matrix_row() · src/gui.rs L3451
- ← calls · .render_network() · src/gui.rs L5353
- ← calls · .render_power() · src/gui.rs L4429
- ← calls · .render_profile_watchdog_banner() · src/gui.rs L3110
- ← calls · .render_rust_power_scheme_manager() · src/gui.rs L4803
- ← calls · .render_services() · src/gui.rs L5627
- ← calls · .render_subsystems_card() · src/gui.rs L3332
- ← calls · .render_tweak_card() · src/gui.rs L4356
- ← calls · .startup_card() · src/gui.rs L2599
- ← calls · origin_badge() · src/gui.rs L6640
- → calls · semibold() · src/gui.rs L379
- ← calls · render_diff_badge() · src/gui.rs L6689
- → references · Color32 · внешний символ
- → ?references · Ui · src/ui.rs L244

### origin_badge() · [src/gui.rs:6640](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6640)

`src_gui_origin_badge` · группа 8

- ← calls · .render_matrix_row() · src/gui.rs L3451
- → calls · pill_badge() · src/gui.rs L6611
- → references · TweakOrigin · src/inspector.rs L21
- → ?references · Ui · src/ui.rs L244

### net_metric_card() · [src/gui.rs:6649](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6649)

`src_gui_net_metric_card` · группа 8

- ← calls · .render_network() · src/gui.rs L5353
- → calls · card_alt_frame() · src/gui.rs L6405
- → calls · semibold() · src/gui.rs L379
- → calls · progress_bar() · src/gui.rs L6676
- → ?references · Ui · src/ui.rs L244

### progress_bar() · [src/gui.rs:6676](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6676)

`src_gui_progress_bar` · группа 8

- ← calls · net_metric_card() · src/gui.rs L6649
- → references · Color32 · внешний символ
- → ?references · Ui · src/ui.rs L244

### render_diff_badge() · [src/gui.rs:6689](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6689)

`src_gui_render_diff_badge` · группа 8

- ← calls · .render_gpu_table() · src/gui.rs L3846
- ← calls · render_audit_mini_table() · src/gui.rs L6706
- → calls · pill_badge() · src/gui.rs L6611
- → references · RegDiffStatus · src/registry.rs L56
- → ?references · Ui · src/ui.rs L244

### render_audit_mini_table() · [src/gui.rs:6706](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6706)

`src_gui_render_audit_mini_table` · группа 8

- ← calls · .registry_rows() · src/gui.rs L4197
- ← calls · .render_network() · src/gui.rs L5353
- → calls · render_diff_badge() · src/gui.rs L6689
- → calls · semibold() · src/gui.rs L379
- → references · RegEntryAudit · src/registry.rs L65
- → ?references · Ui · src/ui.rs L244

### render_power_value_editor() · [src/gui.rs:6772](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6772)

`src_gui_render_power_value_editor` · группа 9

- ← calls · .render_rust_power_scheme_manager() · src/gui.rs L4803
- → references · Uuid · внешний символ
- → references · SettingKind · src/power_manager.rs L54
- → ?references · Ui · src/ui.rs L244

### log_color() · [src/gui.rs:6818](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6818)

`src_gui_log_color` · группа 7

- ← calls · .render_bottom_console() · src/gui.rs L2531
- ← calls · .render_toast() · src/gui.rs L2580
- → references · LogLevel · src/gui.rs L138
- → references · Color32 · внешний символ
