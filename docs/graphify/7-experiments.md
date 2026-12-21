# Эксперименты · 3 сценария

Версия [84f19c0](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20). [Все разделы](START-HERE.md) · [Проверки](QA.md) · [Модули](MODULES.md)

![Эксперименты · тестовые данные](screens/experiments.png)

## Прерывания по ядрам · тумблер

**Нет реализации** · Автопривязка IRQ недоступна. Планировщик C# в Device Tweaker существует отдельно и не вызывается из Studio.

**В LLC** · P17 → расчёт и применение либо восстановление назначений GPU, ввода и сети. М. Номера CPU со снимка не являются алгоритмом

**Подтверждение и результат в LLC** · Вопрос при включении, ожидание перезагрузки. Скрыто на ноутбуках. При ошибке применения попытка обратного действия

[Референс, строка 127](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L127) · T189–192, 2495–2506, 2771–2776, 2904, 243–253, A667–669

**Где смотреть в Rust**

[src/extra_pages.rs:368](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L368)

Ссылка на Rust ведёт к контейнеру экрана. Отдельный обработчик не найден.

## MMCSS · приоритеты звука и сети, тумблер

**Частично** · Для известного режима запуска MMCSS меняется только тип запуска службы. Режимы приоритетов в расширенных настройках.

**В LLC** · P18 → подбор и применение либо возврат варианта MMCSS. М

**Подтверждение и результат в LLC** · Вопрос о риске заиканий. Блокировка при конфликте малого буфера и варианта без MMCSS. Пометка перезапуска, при сбое попытка возврата

[Референс, строка 128](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L128) · T198–201, 2507–2518, 2777–2785, 243–253, A670–672

**Где смотреть в Rust**

[src/extra_pages.rs:368](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L368) → [src/extra_pages.rs:399](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L399) → [src/tweaks.rs:296](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L296) → [src/tweaks.rs:306](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L306) → [src/gui.rs:1138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1138) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘inspector’

## «Звук заикается» перед тумблером

**Частично** · План аудионабора MMCSS через реестр, проверка и возможность отката. Результат воспроизведения требует отдельной проверки.

**В LLC** · Следующий вариант P18. М, состав и порядок вариантов неизвестны

**Подтверждение и результат в LLC** · Показывается при наличии следующего варианта. Вопрос о смене, ожидание перезапуска. Аварийный возврат P18 не доказывает восстановление именно предыдущего варианта

[Референс, строка 129](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/docs/reference-map.md#L129) · T2511, 2786–2791, 243–253, A670–672

**Где смотреть в Rust**

[src/extra_pages.rs:368](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L368) → [src/extra_pages.rs:411](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/extra_pages.rs#L411) → [src/tweaks.rs:381](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/tweaks.rs#L381) → [src/gui.rs:1138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1138) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346)

Смежные модули для поиска проверок в [TESTS.md](TESTS.md) · ‘tweaks’, ‘inspector’
