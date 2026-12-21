# Дополнительно · 4 сценария

Версия [84f19c0](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20). [Все разделы](START-HERE.md) · [Проверки](QA.md) · [Модули](MODULES.md)

## Первый запуск · шаг и подсказка, снизу «Назад», «Далее», «Пропустить»

**Нет реализации** · Отдельного сценария первого запуска или обновления LLC нет.

**В LLC** · Те же карточки по шагам часового пояса, драйверов, экрана, устройств, звука, защиты и обновлений. Изменение защит исключено

**Подтверждение и результат в LLC** · Смена шага запоминается. Вариант пропуска при отсутствии поддерживаемого GPU. Возможна блокировка шага драйвера чипсета

[Референс, строка 135](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L135) · T877–878, 2873–2887, 2916–2956, 2959–2974

**Где смотреть в Rust**

[src/gui.rs:2679](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2679)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## Последний шаг · «Готово» и окно после перезапуска

**Нет реализации** · Отдельного сценария первого запуска или обновления LLC нет.

**В LLC** · Завершение мастера, запоминание исходной автозагрузки, затем сводка. М

**Подтверждение и результат в LLC** · При необходимости отдельный вопрос о перезапуске, позднее «Понятно / Отлично»

[Референс, строка 136](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L136) · T2922, 2960–2968, 3014–3019

**Где смотреть в Rust**

[src/gui.rs:2679](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2679)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## Уведомления о новой версии

**Нет реализации** · Отдельного сценария первого запуска или обновления LLC нет.

**В LLC** · Фоновая проверка и информационное окно изменений продукта

**Подтверждение и результат в LLC** · Сведения о выпуске не доказывают работу заявленных исправлений. Внешние обращения LLC исключены

[Референс, строка 137](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L137) · T3020–3030, 3053–3078, 3090–3108

**Где смотреть в Rust**

[src/gui.rs:2679](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2679)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## При первом показе и повторной активации

**Частично** · При запуске обновляется снимок. Повторное чтение через F5.

**В LLC** · Чтение состояния, проверка версии драйвера, условный запуск мастера и контроль после перезагрузки. При возврате после неудачи установки запрашиваются сведения заново

**Подтверждение и результат в LLC** · Автоматически. Сопутствующие действия LLC с установочным файлом и заданиями исключены из старта Studio

[Референс, строка 138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L138) · T1915–1919, 3052, 3080–3108

**Где смотреть в Rust**

[src/gui.rs:2679](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2679) → [src/gui.rs:513](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L513) → [src/gui.rs:1135](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1135) → [src/inspector.rs:565](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/inspector.rs#L565)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘diagnostics’, ‘inspector’
