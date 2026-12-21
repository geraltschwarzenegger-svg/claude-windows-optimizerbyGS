# Windows · 12 сценариев

Версия [84f19c0](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20). [Все разделы](START-HERE.md) · [Проверки](QA.md) · [Модули](MODULES.md)

![Windows · тестовые данные](screens/windows.png)

## Печать

**Частично** · Spooler · меняется только Start существующей службы. Тип запуска отличается от текущего состояния процесса. При неизвестном статусе переход в Windows.

**В LLC** · S02 → подсистема печати, службы, дополнительные компоненты, PDF и действия оболочки. М

**Подтверждение и результат в LLC** · Вопрос при отключении. В обе стороны пометка перезапуска. Проверка только Spooler не покрывает все компоненты

[Референс, строка 93](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L93) · T2453–2455, 2731–2734, A329–358

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/extra_pages.rs:220](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L220) → [src/gui.rs:1138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1138) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘registry’, ‘win_sandbox’, ‘tweaks’

## Поиск по файлам

**Частично** · WSearch · меняется только Start существующей службы. Тип запуска отличается от текущего состояния процесса. При неизвестном статусе переход в Windows.

**В LLC** · S03 → служба индексации Windows Search. М

**Подтверждение и результат в LLC** · Вопрос при выключении. Проверяется режим запуска службы

[Референс, строка 94](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L94) · T374, 2471–2473, 2759–2762, A359–361

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/extra_pages.rs:220](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L220) → [src/gui.rs:1138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1138) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘registry’, ‘win_sandbox’, ‘tweaks’

## Microsoft Store

**Переход** · Открыть Microsoft Store. Системная политика не изменяется.

**В LLC** · R11 → удаление пакета либо восстановление магазина Windows. М

**Подтверждение и результат в LLC** · Вопрос при удалении. Сверка наличия пакета у пользователя

[Референс, строка 95](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L95) · T376, 2474–2475, 2763–2766, A724–757

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Bluetooth

**Переход** · Открыть Bluetooth. Системная политика не изменяется.

**В LLC** · S07 → группа связанных служб Bluetooth. М

**Подтверждение и результат в LLC** · Вопрос при выключении, при возврате попытка запуска основной службы. Исправность подключений отдельно не проверяется

[Референс, строка 96](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L96) · T254, 374, 2727–2730, A362–364

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Microsoft Defender и * дополнительная карточка «Открыть»

**Только просмотр** · Переход в «Безопасность Windows». Отключение защит и автоматическая оценка не предусмотрены.

**В LLC** · Защита Windows

**Подтверждение и результат в LLC** · Изменение защит исключено

[Референс, строка 97](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L97) · T1390–1406, 2673–2686

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343) → [src/registry.rs:319](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L319)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Целостность памяти (VBS)

**Только просмотр** · Переход в «Безопасность Windows». Отключение защит и автоматическая оценка не предусмотрены.

**В LLC** · Защита Windows

**Подтверждение и результат в LLC** · Изменение защит исключено

[Референс, строка 98](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L98) · T1410, 2687–2692

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343) → [src/registry.rs:319](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L319)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Автообновление Windows

**Переход** · Открыть Windows Update. Системная политика не изменяется.

**В LLC** · Обновления Windows

**Подтверждение и результат в LLC** · Ограничение защитных обновлений исключено. В референсе предусмотрен переход в Центр обновления, в Home карточка скрыта

[Референс, строка 99](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L99) · T1420, 2693–2701, 2895

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Драйверы через Windows Update

**Переход** · Открыть Windows Update. Системная политика не изменяется.

**В LLC** · U03 → политика получения драйверов через Windows Update. М

**Подтверждение и результат в LLC** · При исключении драйверов вопрос, при возврате сразу. Не устанавливает драйвер вручную

[Референс, строка 100](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L100) · T373, 2702–2705, A365–368

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Брандмауэр Windows

**Только просмотр** · Переход в «Безопасность Windows». Отключение защит и автоматическая оценка не предусмотрены.

**В LLC** · Защита Windows

**Подтверждение и результат в LLC** · Изменение защит исключено

[Референс, строка 101](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L101) · T1440, 2741–2744

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343) → [src/registry.rs:319](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L319)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Проверка CFG в программах

**Только просмотр** · Переход в «Безопасность Windows». Отключение защит и автоматическая оценка не предусмотрены.

**В LLC** · Защита Windows

**Подтверждение и результат в LLC** · Изменение защит исключено

[Референс, строка 102](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L102) · T1450, 2745–2751

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343) → [src/registry.rs:319](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L319)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Защиты процессов

**Только просмотр** · Переход в «Безопасность Windows». Отключение защит и автоматическая оценка не предусмотрены.

**В LLC** · Защита Windows

**Подтверждение и результат в LLC** · Изменение защит исключено

[Референс, строка 103](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L103) · T1460, 2752–2758

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343) → [src/registry.rs:319](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L319)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’

## Дополнительно

**Studio** · Переходы к планировщику, игровым настройкам и списку служб.

**Где смотреть в Rust**

[src/extra_pages.rs:191](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L191) → [src/gui.rs:4058](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4058) → [src/gui.rs:5627](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5627)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘registry’
