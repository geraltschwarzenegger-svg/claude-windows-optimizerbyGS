# Обслуживание · 5 сценариев

Версия [84f19c0](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20). [Все разделы](START-HERE.md) · [Проверки](QA.md) · [Модули](MODULES.md)

![Обслуживание · тестовые данные](screens/maintenance.png)

## Системный диск · свободно из общего, «Освободить место»

**Переход** · Страница хранилища. Без удаления файлов и принудительного снятия резерва. Статус резерва читается отдельно.

**В LLC** · Clean → временные файлы, отчёты и дампы, кэш обновлений, старые установщики NVIDIA, резерв обновлений, хранилище компонентов. М

**Подтверждение и результат в LLC** · Сразу. Шесть этапов, сумма освобождения из отчётов, пропуски при занятости и перечень ошибок. Удаление необратимо

[Референс, строка 109](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L109) · T1479, 2490–2491, 2649, 258–283

**Где смотреть в Rust**

[src/extra_pages.rs:318](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L318) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘health’, ‘equipment’

## Что запускается вместе с Windows · «Показать / Обновить»

**Частично** · Список записей Run и доступ к параметрам автозагрузки. Повторное чтение через F5.

**В LLC** · Startup → перечисление программ, задач и служб, сопоставление нового с известным. М

**Подтверждение и результат в LLC** · Сразу, список в той же странице. Новые первыми, счётчик включённых, подпись, тип, источник и причины блокировки

[Референс, строка 110](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L110) · T2651, 293–305, 2188–2221

**Где смотреть в Rust**

[src/extra_pages.rs:318](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L318) → [src/gui.rs:2599](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2599) → [src/startup.rs:141](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L141)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘startup’

## Строка автозагрузки · тумблер

**Переход** · Изменения автозагрузки выполняются вручную в Windows.

**В LLC** · O03 → смена состояния одного элемента по ID и повторное перечисление. М

**Подтверждение и результат в LLC** · Зафиксированные позиции недоступны. Предупреждение для обновления браузера. Изменение касается следующего входа

[Референс, строка 111](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L111) · T2075, 2222–2228, 295–303

**Где смотреть в Rust**

[src/extra_pages.rs:318](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L318) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘startup’

## LLC Optimizer · проверка при входе

**Частично** · Ручная проверка без установки фонового агента.

**В LLC** · O01 → системная задача. Фактическое расписание задаётся в М, интерфейс сообщает о двух минутах

**Подтверждение и результат в LLC** · При выключении вопрос. Чтение существования задачи, её состояния и отметки последней проверки

[Референс, строка 112](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L112) · T361, 1499, 2520–2523, 2706–2709, A674–676

**Где смотреть в Rust**

[src/extra_pages.rs:318](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L318) → [src/extra_pages.rs:361](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L361) → [src/gui.rs:1135](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1135) → [src/inspector.rs:565](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L565)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘diagnostics’, ‘inspector’

## Резерв Windows и медиасеансы

**Studio** · Запрос DISM только на чтение и количество доступных сеансов через WinRT.

**Где смотреть в Rust**

[src/extra_pages.rs:318](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L318) → [src/studio_pages.rs:918](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L918) → [src/health.rs:96](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L96) → [src/health.rs:130](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L130)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘health’, ‘equipment’
