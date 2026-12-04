![Exovance Windows Optimizer на Rust — Шинобу и Канаэ Кочо в лунном саду](docs/assets/exovance-v3-cover.webp)

![Возможности Exovance — Windows Tuning, GPU AMD и NVIDIA, службы, реестр, задержки и FPS, рабочий стол](docs/assets/exovance-v3-features.webp)

# Exovance для Windows

Exovance — консольный инструмент для настройки питания, видеокарт, проводных сетевых адаптеров и системных параметров Windows. Можно посмотреть состояние ПК, применить отдельный профиль и открыть журнал, чтобы увидеть результат операции.

**Текущий выпуск — `0.3.0-preview.2` для Windows x64.** Основной файл содержит меню, три схемы питания, Device Tweaker v2 и NVIDIA Profile Inspector с профилем. Скачай `Exovance.exe` и запусти его. [**Скачать Exovance.exe**][exe] · [SHA256][sha] · [ZIP][zip] · [Страница релиза][release]

[Быстрый старт](#быстрый-старт) · [Что изменилось](#что-изменилось) · [Зачем Rust](#зачем-rust) · [Схемы питания](#схемы-питания) · [Диагностика и откат](#диагностика-и-откат)

## Быстрый старт

1. **Открой `Exovance.exe`.** При обычном запуске Windows запросит права администратора через UAC. После подтверждения откроются рабочие разделы. Если отменить запрос, приложение откроет режим просмотра.
2. **Найди нужный пункт.** Стрелки перемещают курсор, `/` ищет раздел по названию, `F1` открывает справку. `Esc` возвращает назад.
3. **Прочитай действие перед нажатием `Enter`.** В текущей версии активировать схему питания, запустить отдельный GPU- или сетевой профиль и применить ряд других изменений можно одним нажатием. Выбор команды применения запускает операцию сразу. Результат и путь к резервной копии появятся в журнале.

![Главное меню Exovance 0.3.0-preview.2 с выбранным разделом GPU и справкой справа](docs/assets/exovance-v3-terminal.webp)

Чтобы посмотреть меню без запроса UAC или собрать отчёт о ПК, открой PowerShell в папке с EXE:

```powershell
.\Exovance.exe --demo
.\Exovance.exe --diagnose
```

В деморежиме доступны меню и справка. GPU-раздел в рабочем режиме ищет поддерживаемые PCI-видеокарты **AMD и NVIDIA**. Если адаптер не появляется, проверь, что открыт рабочий режим, и посмотри результат `--diagnose`. [Реализация GPU][gpu] · [Ресурсы и справка по CMD](docs/SETUP-AND-TROUBLESHOOTING.md)

## Что изменилось

| Этап | Что появилось |
| --- | --- |
| **CMD v2** | В исходное консольное меню добавили предварительную проверку, русскую справку по F1 и явные подтверждения для широких пакетов Auto и QOL. |
| **Rust 0.1** | Появились терминальный интерфейс с поиском, адаптация к ширине окна, журналы и диагностика. Меню и справка стали ждать ввода или изменения размера окна. Позже выпуск собрали в один EXE с ресурсами внутри. |
| **Rust 0.2** | GPU, проводная сеть, MMCSS и ряд системных разделов получили нативную реализацию. Появились JSON-копии изменяемых значений реестра, отдельное меню восстановления и выбор максимальной частоты обновления дисплея через Win32. |
| **Rust 0.3** | Добавили **Exovance V3 04.12.2026** и встроенный **Power Scheme Manager**. В `0.3.0-preview.2` обычный запуск сам запрашивает UAC, отдельные действия стали доступны по Enter, исправился запуск отображения скрытых параметров питания в панели управления. |

[История CMD v2](CHANGELOG.md) · [Rust 0.2](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/tag/exovance-rust-v0.2.0-preview.1) · [Rust 0.3][release]

## Зачем Rust

Перенос начался с интерфейса и схем питания. Это позволило собрать один Windows EXE и сохранить доступ к существующим функциям CMD через встроенный PowerShell 5.1. Следующим шагом стали операции, где удобнее напрямую читать состояние Windows и проверять результат записи. [Описание Rust-версии](EXOVANCE-RUST/README.md)

- **Обнаружение оборудования.** Нативный GPU-раздел связывает PCI-устройство AMD или NVIDIA с веткой его драйвера. Сетевой раздел работает с физическими проводными адаптерами и различает `NDIS` и `NetAdapterCx`. Определение устройства и применение профиля теперь выполняются отдельными этапами. [GPU][gpu] · [Сеть][network]
- **Управление системой.** Rust ведёт операции с реестром и общий журнал. В тестах реестр можно подменить моделью в памяти и проверить сохранение, запись и восстановление значений. [Реестр и JSON-копии][registry] · [Системные действия][tweaks]
- **Питание и дисплей.** Встроенный менеджер обращается к `powrprof.dll`. Импорт и экспорт `.pow` используют системный `powercfg.exe`. Настройка частоты обновления использует Win32 и проверяет выбранный режим перед применением. [Схемы питания][power] · [Power Scheme Manager][manager] · [Дисплей][launchers]

Для **QOL, автозагрузки, энергосбережения устройств, драйверов и Auto Registry Tweaks** EXE по-прежнему запускает встроенный Windows PowerShell 5.1. Его меню и ответы проходят через JSON-канал между PowerShell и Rust. Отдельные программы, включая Device Tweaker v2 и NVIDIA Profile Inspector, запускаются из раздела «Приложения». Дополнительные утилиты и установщики можно подключить из внешнего комплекта через `--root`. [PowerShell-мост](EXOVANCE-RUST/bridge/) · [Встроенные ресурсы](EXOVANCE-RUST/src/bundle.rs)

## Что есть в рабочем меню

| Раздел | Что можно сделать |
| --- | --- |
| **GPU** | Найти поддерживаемый PCI-адаптер AMD или NVIDIA, выбрать устройство и применить либо вернуть настройки профиля драйвера. [Исходник][gpu] |
| **Настройки сети** | Применить профиль `Esports Low-Jitter` или `Original LLC v2` к физическому Ethernet. Профили меняют параметры драйвера и обработки трафика. [Исходник][network] |
| **Система и игры** | Управлять FSO, HAGS, Game Bar, Game Mode, MMCSS, приоритетами и отдельными параметрами ядра. В разделе служб доступны `Safe Gaming` и классический набор LLC. [Исходник][tweaks] |
| **Приложения и дисплей** | Открыть Device Tweaker v2, NVIDIA Profile Inspector или Power Scheme Manager. Команда `Display: Set Highest Refresh Rate` выбирает доступный режим с максимальной частотой, поэтому может изменить и разрешение. [Исходник][launchers] |

## Схемы питания

В **«Схемах питания»** можно выбрать **Exovance V3 04.12.2026**, **Exovance v2** или **Exovance v2.3 (Arsenza)**. При переключении приложение сначала экспортирует текущую схему в файл `.pow`, затем проверяет, что Windows сообщила ожидаемый GUID активной схемы. [Исходник][power] · [Скачать только Exovance V3 (.pow)][v3-pow]

**V3 рассчитана на стационарный ПК.** В ней явно заданы `EPP=0`, `PERFBOOSTMODE=2`, минимум незапаркованных ядер `100%`, отключение PCIe ASPM и таймеров экрана и сна. Файлы `EXOVANCE-V2A.pow` и `Exovance-V3-04.12.2026.pow` в текущем дереве содержат одну схему. Отдельный установщик V3 также доступен в релизе. [Описание схемы](POWER-PLAN/EXOVANCE-V2A.md) · [Автономный установщик][v3-bat] · [Microsoft о PERFBOOSTMODE](https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/options-for-perf-state-engine-perfboostmode)

**Power Scheme Manager** доступен из «Схем питания» и «Приложений». Он позволяет сравнить две схемы по значениям AC и DC, проверить активную схему по 32 целевым настройкам профиля V3, изменить отдельные значения и показать скрытые параметры в панели управления. Сравнение показывает настройки, которые видит Windows. Влияние на 1% low, время кадра и задержку ввода следует измерять на конкретном ПК. [Исходник][manager]

## Диагностика и откат

| Нужно | Где искать |
| --- | --- |
| **Проверить комплект и PowerShell** | `Exovance.exe --check` запускает предварительную проверку без применения твиков. |
| **Посмотреть состояние ПК** | `Exovance.exe --diagnose` выводит JSON со схемами питания, комплектными ресурсами, обнаруженными поддерживаемыми GPU, проводными адаптерами и отдельными значениями реестра. |
| **Разобрать результат действия** | «Открыть журнал текущего запуска» открывает `report.txt`. События и вывод лежат в `%LOCALAPPDATA%\Exovance\logs\rust\<сеанс>`. |
| **Восстановить записанные значения реестра** | Пункт «Откат настроек из резервной копии (JSON)» восстанавливает значения, сохранённые поддерживаемыми нативными действиями. |
| **Восстановить схему питания** | В папке сеанса находится экспорт `power-before-<ID>.pow`. Это отдельная копия схемы питания. |

JSON-откат касается сохранённых значений реестра. Для схем питания используется `.pow`, а у PowerShell-пакетов Auto и QOL и у внешних программ свои механизмы работы. Перед отправкой журнала проверь, какие пути и сведения об устройствах в нём остались. [Диагностика](EXOVANCE-RUST/src/diagnostics.rs) · [Код восстановления][registry]

## Исходники и документация

- **Rust и сборка EXE.** Интерфейс, нативные модули, тесты и инструкция по сборке. [EXOVANCE-RUST](EXOVANCE-RUST/) · [Проверки GitHub Actions](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/actions)
- **Командная версия.** CMD v2 и исходная версия LLC доступны для запуска и сравнения. [CMD v2](Low-Latency-Corp-Menu_v2.cmd) · [Оригинал](Low-Latency-Corp-Menu_SPI_24H2_VisualizationFix.cmd) · [Техническое сравнение](docs/COMPARISON.md)
- **Настройки и происхождение компонентов.** Подробности сетевых твиков и русской справки, сведения о Device Tweaker и NVPI-R. [Сетевые твики CMD](docs/NETWORK-TWEAKS.md) · [Справка CMD](docs/RUSSIAN-MENU-HELP.md) · [Авторы Device Tweaker](DEVICE-TWEAKER-V2/CREDITS.md) · [NVPI-R](Resources/NVIDIA-PROFILE-INSPECTOR/README.md)
- **Совместимость и ошибки.** Сборка и проверки в CI охватывают запуск и изолированные сценарии. Работа с конкретным драйвером и результат на реальном ПК зависят от конфигурации. [Аудит Windows 11 26H2](docs/WINDOWS-26H2-RESEARCH.md) · [Сообщить об ошибке](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/issues)

[exe]: https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-rust-v0.3.0-preview.2/Exovance.exe
[sha]: https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-rust-v0.3.0-preview.2/Exovance.exe.sha256
[zip]: https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-rust-v0.3.0-preview.2/Exovance-Rust-Windows-x64.zip
[release]: https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/tag/exovance-rust-v0.3.0-preview.2
[v3-pow]: https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-rust-v0.3.0-preview.2/Exovance-V3-04.12.2026.pow
[v3-bat]: https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-rust-v0.3.0-preview.2/Install-Exovance-V3-04.12.2026.bat
[gpu]: EXOVANCE-RUST/src/gpu.rs
[network]: EXOVANCE-RUST/src/network.rs
[registry]: EXOVANCE-RUST/src/registry.rs
[tweaks]: EXOVANCE-RUST/src/tweaks.rs
[power]: EXOVANCE-RUST/src/power.rs
[manager]: EXOVANCE-RUST/src/power_manager.rs
[launchers]: EXOVANCE-RUST/src/launchers.rs
