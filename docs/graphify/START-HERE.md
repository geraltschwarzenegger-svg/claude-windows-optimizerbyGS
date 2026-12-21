# Exovance · вход в проект для нового чата

[Ветка](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/feat/studio-native-seven) · [исходники сборки](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/tree/84f19c02a5beb3df6c161e61fbf339a4dfba1a20) · [проверка Windows](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/actions/runs/50794506383) · [27 изменённых файлов](CHANGES.md)

Срез кода `84f19c02a5beb3df6c161e61fbf339a4dfba1a20`. Основа — тег `exovance-studio-v0.2.3` (`4913c79`). Ветка `feat/studio-native-seven` содержит новую реализацию, графы и документацию. Номер пакета Cargo остался 0.2.3. Релиз новой версии и слияние не выполнялись.

## Как передать контекст

Прикрепите ZIP к новому чату и добавьте конкретную задачу к [первому сообщению](FIRST-MESSAGE.txt). Если чат не открывает архив, используйте [текстовый конспект](EXOVANCE-CONTEXT.txt). Без вложения или ссылки другой чат может не видеть эту работу. Этот снимок не обновляется автоматически.

> Работаем над Exovance. Прочитай START-HERE.md и QA.md из пакета. Используй routes.json для кнопок, MODULES.md для модулей, TESTS.md для проверок. Ветка feat/studio-native-seven, код 84f19c02 от exovance-studio-v0.2.3. Сначала сверь текущую ветку и правки. Сравни нужные функции с актуальным кодом. Связи INFERRED нужно проверять. Не путай Rust Studio и C# Device Tweaker. Сохрани ручное подтверждение изменений, резервирование, проверку и откат. Не запускай сторонние программы и скрипты, не отключай защиты Windows, не публикуй персональные данные. Без отдельного разрешения не делай merge и GitHub Release. Моя следующая задача — …

## Что открыть

- [История решений и ответы по MSI, IRQ, Competitive, USB и RSS](DECISIONS.md) помогают отличить прежние обсуждения от текущей задачи.

- **Кнопка или настройка**. Найдите её по русской подписи в [routes.json](routes.json) или откройте нужный экран ниже. Поле anchors хранит точки проверки в исходниках, отсчёт строк с единицы. Встроенный поиск по действиям и узлам работает в [Navigator.html](Navigator.html) после скачивания, без сервера.
- **Код**. [MODULES.md](MODULES.md) ведёт к 30 карточкам Rust. [REPOSITORY.md](REPOSITORY.md) перечисляет файлы общего графа. [DEVICE-TWEAKER.md](DEVICE-TWEAKER.md) разбирает C# отдельно. Индекс охватывает исходники, которые распознал анализатор.
- **Проверки**. [QA.md](QA.md), [104 теста](TESTS.md), [машиночитаемые результаты](tests.json), [профили и их контрольные суммы](PROFILES.md), [незавершённое и риски](NEXT.md).
- **Границы переноса**. [Статическая карта LLC](../../Exovance-Studio/docs/reference-map.md) описывает референс. Реализация Studio указана отдельно для каждого из 69 элементов. 12 дополнительных записей описывают собственные сценарии Studio.
- **Сборка**. Для полной пересборки нужен checkout репозитория с ресурсами и тестовыми зависимостями. Архив содержит код Rust для чтения. EXE, внешние программы, оригиналы PS1, личные логи и секреты в архив контекста не входят.

## Сценарии

1. [Окно](0-shell.md) · 7
2. [Главная](1-home.md) · 15
3. [Железо](2-hardware.md) · 19
4. [Игры](3-games.md) · 12
5. [Windows](4-windows.md) · 12
6. [Обслуживание](5-maintenance.md) · 5
7. [Вид и время](6-style.md) · 4
8. [Эксперименты](7-experiments.md) · 3
9. [Дополнительно](8-advanced.md) · 4

## Три графа Graphify 0.9.120

| Область | Узлы | Связи | Группы | Файлы |
|---|---:|---:|---:|---|
| Весь репозиторий | 5 357 | 15 628 | 144 | [JSON](../../graphify-out/graph.json) · [отчёт](../../graphify-out/GRAPH_REPORT.md) · [обзор](../../graphify-out/graph.html) |
| Studio на Rust | 1 227 | 3 572 | 52 | [JSON](../../Exovance-Studio/graphify-out/graph.json) · [отчёт](../../Exovance-Studio/graphify-out/GRAPH_REPORT.md) · [детали](../../Exovance-Studio/graphify-out/graph.html) |
| Device Tweaker на C# | 1 692 | 5 320 | 71 | [JSON](device-tweaker/graph.json) · [отчёт](device-tweaker/GRAPH_REPORT.md) · [детали](device-tweaker/graph.html) |

Эти срезы пересекаются. Складывать их размеры нельзя. Для общего графа стандартный HTML объединил 5 357 узлов в 144 группы. Полный состав есть в JSON. Визуализация Graphify использует vis-network с CDN. Локальный Navigator не требует доступа к сети для поиска и чтения связей.

## Как интерпретировать сведения

1. EXTRACTED указывает на синтаксически извлечённую связь. INFERRED — гипотеза, требующая сверки. Один и тот же символ может существовать в тестовой и рабочей реализации, под разными cfg. Проверяйте путь, признак Windows и точку вызова.
2. Карточка маршрута — ручная навигация по исходникам, включая передачу через mpsc. Это не трасса исполнения. Для «Нет реализации» переход ведёт к экрану, где действие искали. Ссылки на тестовые модули помогают искать проверки и не означают, что весь сценарий проверен.
3. Код извлечён локально, в режиме code-only. Тексты и медиаданные не проходили семантический анализ Graphify. Скриншоты, матрица референса, сопоставление маршрутов и результаты CI приложены отдельными слоями.
4. Граф фиксирует ревизию кода перед добавлением материалов передачи. Если HEAD другой, сравните файлы кода с ревизией выше. Наличие старой функции в графе не означает её доступность. Особенно это касается исторического TUI, PowerShell-моста и операций с UAC.

## Пять быстрых маршрутов

- **V5** · [src/studio_pages.rs:448](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L448) → [src/gui.rs:1882](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1882) → [src/nvidia/plan.rs:239](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L239) → [src/nvidia/plan.rs:246](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L246) → [src/nvidia/plan.rs:213](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L213). Глобальный профиль драйвера. Фактическое число изменений зависит от доступных совпадений, типа питания и пользовательских настроек.
- **Схемы** · [src/studio_pages.rs:619](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L619) → [src/gui.rs:1274](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1274) → [src/power.rs:416](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L416) → [src/power.rs:340](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L340) → [src/power.rs:321](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L321). Статус Windows проверяется повторно. При ошибке есть отдельная ветка восстановления.
- **Реестр** · [src/gui.rs:1138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1138) → [src/registry.rs:346](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L346) → [src/registry.rs:541](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/registry.rs#L541) → [src/win_sandbox.rs:64](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs#L64). Снимок перед записью, проверка и защищённое восстановление. Последняя ссылка — тест, не рабочий вызов.
- **Realtek** · [src/studio_pages.rs:822](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/studio_pages.rs#L822) → [src/gui.rs:1199](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L1199) → [src/network.rs:491](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L491) → [src/network.rs:532](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/network.rs#L532). Проверяется наличие поддержки свойства, после перезапуска нужно получить новый снимок.
- **Демо** · [src/main.rs:182](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/main.rs#L182) → [src/gui.rs:513](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/gui.rs#L513) → [src/review_data.rs:3](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/review_data.rs#L3) → [src/demo_review.rs:176](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L176) → [src/demo_review.rs:237](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L237). Синтетические данные включаются только при --demo-review. Обычный --demo предназначен для просмотра.

## Команды для следующего разработчика

Рабочий каталог для запросов — корень репозитория. При наличии Graphify 0.9.120 доступны следующие команды.

```sh
git status --short --branch
git diff --stat 84f19c02a5beb3df6c161e61fbf339a4dfba1a20 HEAD -- Exovance-Studio/src Exovance-Studio/Cargo.toml
graphify explain apply_v5 --graph Exovance-Studio/graphify-out/graph.json
graphify path apply_v5 verify --graph Exovance-Studio/graphify-out/graph.json
graphify affected apply_with_backup --graph Exovance-Studio/graphify-out/graph.json
graphify diagnose multigraph --graph Exovance-Studio/graphify-out/graph.json
```

[Пересборка графов и формат данных](FORMAT.md). Установка MCP, фоновые наблюдатели и автоматическое обновление не требуются.
