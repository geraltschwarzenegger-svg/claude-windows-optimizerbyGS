# Железо · 19 сценариев

Версия [84f19c0](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20). [Все разделы](START-HERE.md) · [Проверки](QA.md) · [Модули](MODULES.md)

![Железо · тестовые данные](screens/hardware.png)

## Первым для AMD · драйвер чипсета, «Установить / Открыть amd.com»

**Нет реализации** · Нет автоматической установки чипсета AMD.

**В LLC** · SW08 → проверка CPU и запрос установки драйвера чипсета. М

**Подтверждение и результат в LLC** · Сразу. После ошибки ссылка производителя, после установки ожидается перезапуск

[Референс, строка 47](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L47) · T1060, 2250, 2628, 2154, A163–168

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## Модель NVIDIA · «Переустановить / Обновить драйвер / Собрать и поставить»

**Частично** · Название и версия драйвера, переход к выбранному GPU или странице NVIDIA. Сравнение с последней версией и переустановка отсутствуют.

**В LLC** · Сопоставление версии первого найденного GPU NVIDIA с доступной → загрузка, установка драйвера, настройка G01 и G02, E04, восстановление питания и экрана через М

**Подтверждение и результат в LLC** · Вопрос о скачивании. Прогресс, ошибка или запрос перезапуска. Изменение установщика исключено

[Референс, строка 48](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L48) · T33–124, 181–188, 2116, 2258–2266, 2623–2626, F61–145

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/equipment.rs:211](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L211) → [src/gpu.rs:428](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L428) → [src/gui.rs:3487](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3487) → [src/gui.rs:3501](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3501)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gpu’, ‘equipment’

## «Профиль LLC» · «Применить»

**Частично** · Применить → план доступных параметров V5 → подтверждение → глобальный NVIDIA Base Profile → проверка. Обратная операция через «Копия NVIDIA».

**В LLC** · Profile → разбор NIP → сеанс NVIDIA DRS → поиск или создание профиля, проверка привязки игр, чтение, изменение и сохранение → попытка вернуть выбранный режим GPU

**Подтверждение и результат в LLC** · Сразу. Число принятых и пропусков, ошибка при полном отказе, совет перезапустить открытую игру. Далее обновление фактов. Подробности ниже

[Референс, строка 49](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L49) · T130–168, 181, 229, 2275–2285, 2627, N52–122

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:448](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L448) → [src/gui.rs:677](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L677) → [src/extra_pages.rs:4](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L4) → [src/gui.rs:798](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L798) → [src/gui.rs:1882](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1882) → [src/nvidia/plan.rs:239](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L239) → [src/nvidia/plan.rs:246](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L246) → [src/nvidia/plan.rs:321](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L321) → [src/nvidia.rs:224](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L224) → [src/nvidia/plan.rs:213](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L213)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘nvidia’, ‘nvidia/plan’, ‘nvidia/ids’

## NVIDIA App · «Поставить / Открыть nvidia.com»

**Переход** · Открыть сайт NVIDIA App в браузере. Установщик не изменяется.

**В LLC** · SW09 → установка отдельного ПО, затем дополнительные действия NVIDIA. М

**Подтверждение и результат в LLC** · Вопрос при установке. Если уже установлено, кнопка скрыта. При ошибке ссылка на сайт

[Референс, строка 50](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L50) · T2307–2313, 2811–2814, 255, A169–174

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gpu’, ‘equipment’

## Драйвер Radeon · «Установить / Открыть amd.com»

**Частично** · AMD видна при совместном использовании с NVIDIA. Настройки найденного GPU доступны через Studio. Автоустановки нет.

**В LLC** · G06 и G07 → драйвер и настройка Adrenalin. М

**Подтверждение и результат в LLC** · Вопрос о загрузке. Для ноутбука рекомендация производителя. Ошибка ведёт на сайт. После успешной установки нужен перезапуск

[Референс, строка 51](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L51) · T2315–2327, 2815–2818, 2155, A560–596

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/equipment.rs:211](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L211) → [src/gui.rs:3487](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3487) → [src/gui.rs:3501](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3501)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gpu’, ‘equipment’

## Adrenalin без лишнего · «Применить»

**Нет реализации** · Модификация пакета Radeon не переносилась.

**В LLC** · G07 → параметры фоновых функций и компонентов AMD. М

**Подтверждение и результат в LLC** · Сразу, повторное чтение состояния. Полнота отката не установлена

[Референс, строка 52](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L52) · T1120–1122, 2328, 2819, A577–596

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## Экран · монитор и текущий режим, «Выставить максимум»

**Реализовано** · Выбрать выход с доступным повышением частоты, подтвердить, повторно проверить устройство и режим. CDS_TEST, запись, перечитывание и попытка вернуть режим при расхождении. Клоны делят выход.

**В LLC** · Перечисление активных дисплеев, выбор 32-битного режима по площади, затем по частоте. ChangeDisplaySettingsEx для **всех** активных дисплеев

**Подтверждение и результат в LLC** · Сразу. Обрабатывает код необходимости перезапуска и ошибки отдельно по дисплеям. Автоотката по таймеру не найдено

[Референс, строка 53](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L53) · T1131, 2630–2635, D40–73

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:503](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L503) → [src/gui.rs:1829](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1829) → [src/launchers.rs:411](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L411) → [src/launchers.rs:201](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L201) → [src/launchers.rs:64](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L64)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘launchers’, ‘equipment’

## G-SYNC · тумблер

**Переход** · G-SYNC в профиле не доказывает аппаратную поддержку. Открывается панель NVIDIA.

**В LLC** · Оценка поддержки VRR и чтение глобального профиля NVIDIA. G13 → группа параметров синхронизации, запись через М

**Подтверждение и результат в LLC** · Сразу, при отсутствии поддержки выводится предупреждение. Глобальный профиль не доказывает активность VRR конкретной игры

[Референс, строка 54](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L54) · T164–166, 2296–2302, 2799, A548–552, N158–178

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘launchers’, ‘equipment’

## Насыщенность · ползунок и процент

**Переход** · Панель NVIDIA. Ползунка насыщенности внутри Studio нет.

**В LLC** · Цифровая интенсивность NVIDIA. М, в N есть перечисление экранов и чтение или установка интенсивности

**Подтверждение и результат в LLC** · Сразу по таймеру во время движения, сохранение после отпускания или закрытия, при отказе пояснение

[Референс, строка 55](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L55) · T2999–3011, A553, N141–157

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘launchers’, ‘equipment’

## Масштабирование · список и «Применить»

**Переход** · Панель NVIDIA. Собственный выбор масштаба отсутствует.

**В LLC** · На весь экран, чёрные полосы, без масштабирования. G15 → конфигурация путей NVIDIA. М

**Подтверждение и результат в LLC** · Список сам не применяет. Кнопка при изменении запускает запись. Конкретный выход пользователь не выбирает

[Референс, строка 56](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L56) · T1956, 2302, 2800–2804, A554, N179–210

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘launchers’, ‘equipment’

## Звук и устройства · флажки выходов и микрофонов, «Применить»

**Переход** · Раздельно перечислены выходы и микрофоны. Управление в настройках звука Windows.

**В LLC** · Список присутствующих AudioEndpoint → включить или отключить выбранные PnP-устройства → перечитать список

**Подтверждение и результат в LLC** · Флажки откладывают запись до кнопки, второго вопроса нет. Атомарность группы не доказана

[Референс, строка 57](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L57) · T2375–2388, 2652–2666

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘health’, ‘equipment’

## В строках звука · «Без улучшений»

**Переход** · Windows → Звук. Состояние эффектов APO здесь не подтверждается.

**В LLC** · Для подходящих выходов A03 меняет системные эффекты и пытается перезапустить аудиослужбы. М

**Подтверждение и результат в LLC** · Общая кнопка звука. При отказе перезапуска служб изменения ожидают перезагрузки

[Референс, строка 58](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L58) · T346–356, 2381, 2659–2669, A615–635

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘health’, ‘equipment’

## Энергосбережение устройств · «Выключить»

**Переход** · Панель питания Windows. Нет пакетной записи USB и запрета пробуждения.

**В LLC** · E04 → управление энергосбережением устройств. М, точный отбор неизвестен

**Подтверждение и результат в LLC** · Сразу. T230 отбрасывает вывод вызова, отдельные устройства не подтверждаются. Нужна проверка по каждому устройству

[Референс, строка 59](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L59) · T1187, 230, 2648, A35–37

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘health’, ‘equipment’

## Копия NVIDIA

**Studio** · Откат изменений V5 при той же версии драйвера и согласованном состоянии.

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:460](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L460) → [src/gui.rs:1882](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1882) → [src/nvidia/plan.rs:202](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L202) → [src/nvidia/plan.rs:242](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L242) → [src/nvidia/plan.rs:246](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L246)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘nvidia’, ‘nvidia/plan’, ‘nvidia/ids’

## LLC Balanced / Ultimate

**Studio** · Активация .pow после подтверждения и сверки GUID. Ctrl+P в «Железе» открывает план Balanced.

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:619](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L619) → [src/gui.rs:798](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L798) → [src/gui.rs:1274](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1274) → [src/power.rs:416](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L416) → [src/power.rs:340](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L340) → [src/power.rs:174](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L174) → [src/power.rs:321](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L321)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘power’, ‘power_manager’

## Вернуть предыдущую схему

**Studio** · Сеансовая кнопка, только если текущая схема совпадает с ожидаемой.

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/studio_pages.rs:633](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L633) → [src/gui.rs:1901](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1901) → [src/power.rs:389](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L389)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘power’, ‘power_manager’

## GPU Studio

**Studio** · Выбор адаптера и ключей, повторная идентификация и проверка значений.

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/gui.rs:3501](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3501) → [src/gui.rs:3820](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L3820) → [src/gpu.rs:744](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gpu.rs#L744) → [src/gui.rs:1138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1138) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gpu’, ‘equipment’

## Сеть

**Studio** · Вкладка проводного интерфейса и драйвера. Общие параметры NDIS могут затронуть другие адаптеры.

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/gui.rs:5353](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5353) → [src/gui.rs:1199](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1199) → [src/network.rs:532](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L532) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘network’

## Сравнение и редактор AC/DC

**Studio** · Отдельный менеджер. Перед записью параметра экспортируется .pow.

**Где смотреть в Rust**

[src/studio_pages.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L336) → [src/gui.rs:4429](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4429) → [src/gui.rs:4735](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4735) → [src/gui.rs:4803](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4803) → [src/gui.rs:1479](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1479) → [src/power_manager.rs:991](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L991)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘power’, ‘power_manager’
