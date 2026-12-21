# Игры · 12 сценариев

Версия [84f19c0](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20). [Все разделы](START-HERE.md) · [Проверки](QA.md) · [Модули](MODULES.md)

![Игры · тестовые данные](screens/games.png)

## Game Bar · тумблер

**Частично** · Сверка Game Bar / DVR. Для известного состояния план записи реестра, для смешанного — просмотр ключей. Переустановка пакета не выполняется.

**В LLC** · P15 → параметры записи, наличие и установка или удаление пакета оверлея. М

**Подтверждение и результат в LLC** · Вопрос при удалении. На Ryzen с двумя CCD операция пропускается

[Референс, строка 74](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L74) · T2476–2479, 2830–2835, A637–649

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:688](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L688) → [src/tweaks.rs:200](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L200) → [src/tweaks.rs:204](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L204) → [src/gui.rs:1138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1138) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘registry’, ‘win_sandbox’, ‘tweaks’

## Приложение Xbox · «Поставить / Удалить»

**Переход** · Страница Xbox в Store. Установка подтверждается отдельно.

**В LLC** · R15 → пакет приложения Xbox через Store. М

**Подтверждение и результат в LLC** · Вопрос в обе стороны. После проверки наличия меняется кнопка

[Референс, строка 75](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L75) · T2482, 2836–2839, A650–654

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘gpu’

## Сбросить кэш шейдеров · «Сбросить»

**Переход** · Открыть «Хранилище», вручную выбрать кэш DirectX. Studio не удаляет кэш всех производителей.

**В LLC** · G12 → очистка кэша. М, состав каталогов неизвестен

**Подтверждение и результат в LLC** · Вопрос с предупреждением о повторной компиляции. Пусто, объём освобождения, занятые файлы или ошибка разбора. При нуле удалённых файлов ветка пустого кэша опережает проверку занятости

[Референс, строка 76](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L76) · T2650, 284–292

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘gpu’

## Выключить MPO · тумблер

**Частично** · Отключение MPO для двух известных ключей. Возврат из JSON через «Восстановление». Нужна перезагрузка для оценки.

**В LLC** · G05 → системная настройка композитора Windows. М

**Подтверждение и результат в LLC** · Вопрос при отключении MPO, отметка ожидания перезагрузки. К индикатору MPO в NVIDIA Inspector не относится

[Референс, строка 77](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L77) · T342, 2864–2869, A555–559

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:725](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L725) → [src/tweaks.rs:107](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L107) → [src/gui.rs:1138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1138) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346) → [src/gui.rs:5791](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L5791)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘registry’, ‘win_sandbox’, ‘tweaks’

## Настройки под игры · режим питания видеокарты, список и «Применить»

**Переход** · Чтение NVIDIA DRS и переход в панель NVIDIA. Индивидуальной прямой записи из строки нет.

**В LLC** · G04 → режим NVIDIA и динамические состояния GPU. «Стандарт», «Максимум в играх», «Всегда максимум». М

**Подтверждение и результат в LLC** · Без изменения выход. Вопрос для постоянного максимума, на ноутбуках он исключён. Вход в этот режим и выход из него отмечаются до перезапуска

[Референс, строка 78](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L78) · T1954, 2274, 2792–2798, A522–532

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘nvidia’, ‘nvidia/plan’, ‘nvidia/ids’

## Кэш шейдеров без лимита · тумблер

**Переход** · Чтение NVIDIA DRS и переход в панель NVIDIA. Индивидуальной прямой записи из строки нет.

**В LLC** · G09 → ограничение размера кэша в профиле NVIDIA. М

**Подтверждение и результат в LLC** · Вопрос о расходе диска при снятии лимита. Обратная ветка задаёт фиксированный предел. Состояние читается через DRS

[Референс, строка 79](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L79) · T164–166, 2840–2845, A545–547

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘nvidia’, ‘nvidia/plan’, ‘nvidia/ids’

## Приоритет активного окна · тумблер

**Переход** · Показать Win32PrioritySeparation и перейти в расширенную панель Windows.

**В LLC** · P10 → системная политика планирования Windows. М

**Подтверждение и результат в LLC** · Вопрос при отключении, возврат сразу, повторное чтение политики

[Референс, строка 80](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L80) · T341, 2492–2494, 2767–2770, A509–511

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:769](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L769) → [src/gui.rs:4058](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L4058)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘gpu’

## Сжатие памяти · тумблер

**Нет реализации** · Нет подтверждённого управления сжатием памяти.

**В LLC** · P06 → управление сжатием памяти и условно службой SysMain. М

**Подтверждение и результат в LLC** · Вопрос при выключении, перезапуск. Индикатор построен из сохранённого выбора, фактическое состояние требует отдельного запроса

[Референс, строка 81](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L81) · T2456–2459, 2735–2740, A512–520

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## Малый буфер звука · тумблер

**Переход** · Открыть настройки звука. Размер буфера не определён и автоматически не меняется.

**В LLC** · A01 → задача аудиопроцесса. М. В З показаны чтение периодов IAudioClient3 и удержание потока общего режима на минимальном периоде для устройства по умолчанию

**Подтверждение и результат в LLC** · При отключённой MMCSS недоступен. Если уменьшение невозможно, пояснение. При включении вопрос о фоновой работе, треске и сне

[Референс, строка 82](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L82) · T394, 2063, 2396–2401, 2851–2855, A612–614, З64–117

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘health’, ‘equipment’

## Выключить модерацию прерываний · тумблер

**Реализовано** · Только выбранный проводной адаптер с подтверждённой поддержкой. Повторная идентификация устройства перед записью. Перезагрузка вручную и F5 для проверки сохранения.

**В LLC** · N03 → свойство проводных сетевых адаптеров, не только Realtek. М

**Подтверждение и результат в LLC** · При отключении вопрос о нагрузке и разрыве связи. Без адаптера пропуск. Индикатор из выбранного ID не подтверждает сохранность после перезапуска

[Референс, строка 83](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L83) · T2402–2403, 2856–2859, A597–601

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652) → [src/studio_pages.rs:822](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L822) → [src/gui.rs:1199](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1199) → [src/network.rs:491](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L491) → [src/network.rs:532](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L532) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘network’

## Wi-Fi Intel · искать сети реже

**Нет реализации** · Специальное правило не реализовано. Схемы .pow не эквивалентны AC overlay.

**В LLC** · N04 → фоновое сканирование и агрессивность роуминга адаптеров Intel. М

**Подтверждение и результат в LLC** · Вопрос о кратком разрыве связи при включении, без подходящей карты скрыто

[Референс, строка 84](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L84) · T1305–1308, 2860–2863, 2897, A602–611

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## Ноутбук от сети · максимальная производительность

**Нет реализации** · Специальное правило не реализовано. Схемы .pow не эквивалентны AC overlay.

**В LLC** · E07 → наложение режима питания Windows при питании от сети. Обратное действие выбирает сбалансированный режим

**Подтверждение и результат в LLC** · Сразу. На батарее просьба подключить питание. Проверяются код возврата и прочитанный режим

[Референс, строка 85](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L85) · T1315–1318, 2846–2850, 2903, A655–665

**Где смотреть в Rust**

[src/studio_pages.rs:652](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L652)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.
