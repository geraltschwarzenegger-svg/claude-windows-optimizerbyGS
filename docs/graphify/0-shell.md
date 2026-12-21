# Окно · 7 сценариев

Версия [84f19c0](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20). [Все разделы](START-HERE.md) · [Проверки](QA.md) · [Модули](MODULES.md)

## Слева 1–7 · Главная → Железо → Игры → Windows → Обслуживание → Вид и время → Эксперименты

**Навигация** · Семь разделов в порядке референса. Ctrl+1…7. Дополнительные инструменты через «Ещё».

**В LLC** · Выбор одноимённого раздела, смена заголовка и видимых групп в окне

**Подтверждение и результат в LLC** · Сразу, подсветка пункта и прокрутка к началу. Внутренний переход к карточке дополнительно прокручивает её в поле зрения

[Референс, строка 17](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L17) · T857–863, 1681–1686, 1745–1815

**Где смотреть в Rust**

[src/gui.rs:2166](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2166) → [src/gui.rs:2414](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2414) → [src/gui.rs:2679](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2679)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’

## Верх справа · свернуть, закрыть

**Частично** · Свернуть, закрыть, перетащить окно, двойной щелчок по строке заголовка. Возврат к одному экземпляру не проверен.

**В LLC** · Окно. Повторный запуск возвращает существующее окно на передний план

**Подтверждение и результат в LLC** · При установке драйвера вопрос о прерывании, для ряда фоновых задач закрытие блокируется с пояснением. При закрытии возможна отложенная запись ползунков

[Референс, строка 18](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L18) · T325–334, 836–837, 1678–1679, 2998, 3011, 3109–3122

**Где смотреть в Rust**

[src/gui.rs:2166](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2166) → [src/gui.rs:2368](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2368)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’

## Диалог над страницей · основное действие, «Отмена», «Понятно»

**Реализовано** · План перед записью. Escape и «Отмена» снимают запрос. Подтверждение в демо недоступно.

**В LLC** · Возвращает ответ инициатору или закрывает пояснение

**Подтверждение и результат в LLC** · Только положительный ответ продолжает подтверждаемую ветку

[Референс, строка 19](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L19) · T1556–1569, 1600–1635, 1661–1674

**Где смотреть в Rust**

[src/gui.rs:2166](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2166) → [src/gui.rs:677](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L677) → [src/extra_pages.rs:4](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L4) → [src/gui.rs:798](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L798)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’

## Статус под названием, прогресс в карточке

**Частично** · Фоновый канал команд, индикатор занятости, уведомления и журнал. Нет процента для каждой отдельной команды.

**В LLC** · Фоновая работа и отдельное чтение фактов. Для операций по ID диспетчер выбирает применение или обратную ветку

**Подтверждение и результат в LLC** · Блокировка конфликтующих кнопок, этап, результат или ошибка, затем обновление фактов. Не все операции референса выполняются в фоне

[Референс, строка 20](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L20) · T171–180, 243–257, 1971–2000, 2057–2167, 2236–2241, 3039–3049, A808–845

**Где смотреть в Rust**

[src/gui.rs:2166](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2166) → [src/gui.rs:988](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L988) → [src/gui.rs:843](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L843) → [src/gui.rs:2580](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2580) → [src/gui.rs:2531](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2531)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’

## Нижний баннер «Перезагрузить»

**Исключено** · Только сообщение о необходимости перезагрузки. Автоматического перезапуска нет.

**В LLC** · Действия, ожидающие перезапуска Windows

**Подтверждение и результат в LLC** · Вопрос с отменой. Подтверждение у LLC запускает перезагрузку. Для Studio только уведомление без самостоятельного перезапуска

[Референс, строка 21](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L21) · T379–390, 872, 2618, 3032–3037

**Где смотреть в Rust**

[src/gui.rs:2166](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2166) → [src/gui.rs:611](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L611)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’

## Верх справа «Вышла …», «Обновить» в уведомлении

**Нет реализации** · Встроенный загрузчик обновлений LLC исключён.

**В LLC** · Запуск отдельного обновления продукта LLC

**Подтверждение и результат в LLC** · Сразу. Если установщик недоступен, сообщение. Успешный запуск закрывает окно. Чужой механизм исключён

[Референс, строка 22](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L22) · T833–834, 974, 2590–2595, 2822–2828

**Где смотреть в Rust**

[src/gui.rs:2166](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2166)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## Демо и снимки

**Studio** · Данные примера отделены от реального сканирования. Tab, Ctrl+1…7, Ctrl+P и Escape.

**Где смотреть в Rust**

[src/gui.rs:2166](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L2166) → [src/gui.rs:513](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L513) → [src/review_data.rs:3](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/review_data.rs#L3) → [src/demo_review.rs:176](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L176) → [src/demo_review.rs:222](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L222) → [src/demo_review.rs:237](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L237)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’
