# src/extra_pages.rs

Главная, Windows, Обслуживание, Эксперименты и сведения для подтверждения.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/studio_pages.rs (5), src/gui.rs (4), src/tweaks.rs (3), src/host.rs (1), src/network.rs (1)

**Входящие явные связи** · src/gui.rs (5)

**Требуют проверки** · src/studio_pages.rs (12), src/ui.rs (5), src/gui.rs (5)

## Действия

- Окно · Диалог над страницей · основное действие, «Отмена», «Понятно» — Реализовано
- Главная · Верх · кольцо, заголовок, «Проверить сейчас» — Частично
- Главная · Расхождения · «Вернуть настройки» — Частично
- Главная · Расхождения · «Скрыть» — Нет реализации
- Главная · Вернувшиеся приложения · «Удалить», «Скрыть» — Нет реализации
- Главная · Скрытые · «Показать / Свернуть», «Снова проверять» — Нет реализации
- Главная · Новости · «Скрыть» — Нет реализации
- Главная · «Нужно исправить» · «Показать», «Починить», «Скрыть» — Нет реализации
- Главная · Ошибки установки · «Повторить» — Нет реализации
- Главная · Новое в автозагрузке · «Показать», «Оставить» — Частично
- Главная · Мало места · «Освободить место» — Переход
- Главная · «Под твой ПК» · «Оставить Bluetooth», «Применить» — Нет реализации
- Главная · «Следит за ПК» · LLC Optimizer — Нет реализации
- Главная · Отчёт JSON — Studio
- Главная · Сохранить профиль ПК — Studio
- Главная · Восстановление JSON — Studio
- Железо · «Профиль LLC» · «Применить» — Частично
- Windows · Печать — Частично
- Windows · Поиск по файлам — Частично
- Windows · Microsoft Store — Переход
- Windows · Bluetooth — Переход
- Windows · Microsoft Defender и * дополнительная карточка «Открыть» — Только просмотр
- Windows · Целостность памяти (VBS) — Только просмотр
- Windows · Автообновление Windows — Переход
- Windows · Драйверы через Windows Update — Переход
- Windows · Брандмауэр Windows — Только просмотр
- Windows · Проверка CFG в программах — Только просмотр
- Windows · Защиты процессов — Только просмотр
- Windows · Дополнительно — Studio
- Обслуживание · Системный диск · свободно из общего, «Освободить место» — Переход
- Обслуживание · Что запускается вместе с Windows · «Показать / Обновить» — Частично
- Обслуживание · Строка автозагрузки · тумблер — Переход
- Обслуживание · LLC Optimizer · проверка при входе — Частично
- Обслуживание · Резерв Windows и медиасеансы — Studio
- Эксперименты · Прерывания по ядрам · тумблер — Нет реализации
- Эксперименты · MMCSS · приоритеты звука и сети, тумблер — Частично
- Эксперименты · «Звук заикается» перед тумблером — Частично

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### extra_pages.rs · [src/extra_pages.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L1)

`src_extra_pages` · группа 2


### ExovanceGuiApp · [src/extra_pages.rs:3](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L3)

`src_extra_pages_exovanceguiapp` · группа 17

- → method · .system_page() · src/extra_pages.rs L191
- → method · .maintenance() · src/extra_pages.rs L318
- → method · .experiments() · src/extra_pages.rs L368
- → method · .plan_details() · src/extra_pages.rs L4
- → method · .home() · src/extra_pages.rs L99

### .plan_details() · [src/extra_pages.rs:4](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L4)

`src_extra_pages_exovanceguiapp_plan_details` · группа 9

- → calls · is_admin() · src/host.rs L79
- → calls · build_network_ops() · src/network.rs L532
- ← calls · .update() · src/gui.rs L2166
- → references · WorkerCommand · src/gui.rs L145
- ← method · ExovanceGuiApp · src/extra_pages.rs L3
- → ?references · Ui · src/ui.rs L244

### .home() · [src/extra_pages.rs:99](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L99)

`src_extra_pages_exovanceguiapp_home` · группа 17

- → calls · .t() · src/gui.rs L603
- → calls · .link_row() · src/studio_pages.rs L314
- → calls · .startup_card() · src/gui.rs L2599
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/extra_pages.rs L3
- → ?references · Ui · src/ui.rs L244
- → ?calls · semibold() · src/gui.rs L379
- → ?calls · draw_ribbon() · src/gui.rs L6444
- → ?calls · group() · src/studio_pages.rs L183
- → ?calls · heading() · src/studio_pages.rs L195
- → ?calls · row() · src/studio_pages.rs L205

### .system_page() · [src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191)

`src_extra_pages_exovanceguiapp_system_page` · группа 17

- → calls · .quick_tool() · src/studio_pages.rs L330
- → calls · .link_row() · src/studio_pages.rs L314
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/extra_pages.rs L3
- → ?references · Ui · src/ui.rs L244
- → ?calls · section_header() · src/gui.rs L6531
- → ?calls · group() · src/studio_pages.rs L183
- → ?calls · row() · src/studio_pages.rs L205
- → ?calls · switch() · src/studio_pages.rs L271
- → ?calls · heading() · src/studio_pages.rs L195

### .maintenance() · [src/extra_pages.rs:318](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L318)

`src_extra_pages_exovanceguiapp_maintenance` · группа 17

- → calls · .quick_tool() · src/studio_pages.rs L330
- → calls · .startup_card() · src/gui.rs L2599
- → calls · .health_rows() · src/studio_pages.rs L918
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/extra_pages.rs L3
- → ?references · Ui · src/ui.rs L244
- → ?calls · section_header() · src/gui.rs L6531
- → ?calls · group() · src/studio_pages.rs L183
- → ?calls · row() · src/studio_pages.rs L205

### .experiments() · [src/extra_pages.rs:368](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L368)

`src_extra_pages_exovanceguiapp_experiments` · группа 17

- → calls · mmcss_enable_ops() · src/tweaks.rs L296
- → calls · mmcss_disable_ops() · src/tweaks.rs L306
- → calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381
- ← calls · .update() · src/gui.rs L2166
- ← method · ExovanceGuiApp · src/extra_pages.rs L3
- → ?references · Ui · src/ui.rs L244
- → ?calls · section_header() · src/gui.rs L6531
- → ?calls · group() · src/studio_pages.rs L183
- → ?calls · row() · src/studio_pages.rs L205
- → ?calls · switch() · src/studio_pages.rs L271
