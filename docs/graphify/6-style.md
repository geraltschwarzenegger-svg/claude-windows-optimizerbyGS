# Вид и время · 4 сценария

Версия [84f19c0](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20). [Все разделы](START-HERE.md) · [Проверки](QA.md) · [Модули](MODULES.md)

![Вид и время · тестовые данные](screens/style.png)

## Оформление · три миниатюры слева направо «Синее», «Черное», «Светлое»

**Частично** · Синее, графит и лёд меняют подсветку Studio в текущем сеансе. Обои и оформление Windows выбираются отдельно.

**В LLC** · Look → B01 → обои, экран блокировки и связанное оформление пользователя Windows. М

**Подтверждение и результат в LLC** · Выбор другой миниатюры сразу запускает применение. Проверяется код завершения. Чужие изображения не переносятся

[Референс, строка 118](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L118) · T233–237, 2870, A15–34, 382–429

**Где смотреть в Rust**

[src/studio_pages.rs:840](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L840) → [src/gui.rs:6444](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6444) → [src/gui.rs:6531](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L6531)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’

## Прозрачность панели задач · ползунок с процентом

**Переход** · Персонализация Windows, без отдельной шкалы прозрачности.

**В LLC** · Изменение параметра оформления, с обратным пересчётом процента и уведомлением оболочки. М

**Подтверждение и результат в LLC** · Предварительная запись по таймеру, завершение после отпускания или закрытия. Возможна ошибка

[Референс, строка 119](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L119) · T2979–2998

**Где смотреть в Rust**

[src/studio_pages.rs:840](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L840) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’

## StartAllBack · «Поставить / Удалить»

**Переход** · Установленные приложения Windows. Автоустановка и изменение StartAllBack исключены.

**В LLC** · SW07 и I16 → установка и закрепления меню, SW10 → удаление и очистка связанных настроек и закреплений. М

**Подтверждение и результат в LLC** · Вопрос в обе стороны. При ошибке состояние установки требует перепроверки

[Референс, строка 120](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L120) · T2157, 2414, 2805–2810, A175–258

**Где смотреть в Rust**

[src/studio_pages.rs:840](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L840) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’

## Часовой пояс · список и «Применить»

**Переход** · Дата и время Windows. Часовой пояс выбирает пользователь.

**В LLC** · Выбор из системных зон Windows, установка зоны, запуск службы времени и запрос синхронизации

**Подтверждение и результат в LLC** · Список сам не записывает. Кнопка сразу меняет пояс. Успех синхронизации проверяется отдельно по коду процесса. Причина ошибки сети по одному коду не подтверждена

[Референс, строка 121](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L121) · T1952, 2636–2647

**Где смотреть в Rust**

[src/studio_pages.rs:840](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L840) → [src/studio_pages.rs:330](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L330) → [src/gui.rs:1848](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1848) → [src/launchers.rs:343](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/launchers.rs#L343)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘gui’, ‘demo_review’, ‘review_data’, ‘studio_pages’, ‘extra_pages’
