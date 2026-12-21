# Exovance · Каталог и архитектура Rust-кода

Единый справочный документ по всей Rust-кодовой базе репозитория `geraltschwarzenegger-svg/claude-windows-optimizerbyGS`.

Репозиторий содержит два самостоятельных Rust-крейта под Windows x64 (**50 исходных файлов `.rs`, ~1.49 МБ нативного Rust-кода**):

| Крейт | Каталог | Версия | Назначение | Объём Rust |
|---|---|---:|---|---:|
| **Exovance Studio** | `Exovance-Studio/` | `0.0.1` | Основное GPU-ускоренное GUI-приложение (`eframe`/`wgpu`), 7 разделов, Мастер настройки 0 → 100%, NVAPI DRS, WASAPI `IAudioClient3`, безопасная очистка и диагностика Windows 11 | **34 файла · 1 139 КБ (~27 850 строк)** |
| **Exovance Rust (TUI/CLI)** | `EXOVANCE-RUST/` | `0.3.0-preview.4` | Консольная/TUI-оболочка (`ratatui`/`crossterm`) для базового управления реестром, GPU, сетью и схемами питания | **16 файлов · 351 КБ** |

---

## 1. Архитектура `Exovance-Studio` (`v0.0.1`)

```mermaid
flowchart LR
    UI["GUI (eframe / wgpu)\ngui.rs · studio_pages.rs · extra_pages.rs"] --> Worker["Фоновый рабочий поток\nWorkerCommand / WorkerEvent"]
    Worker --> Reg["Реестр и бэкапы\nregistry.rs · tweaks.rs · profile.rs"]
    Worker --> NV["NVIDIA NVAPI / DRS\nnvidia.rs · nvidia/plan.rs · gpu.rs"]
    Worker --> Audio["Звук WASAPI\naudio.rs (IAudioClient3 + SysFx)"]
    Worker --> Power["Питание Windows\npower.rs · power_manager.rs"]
    Worker --> Net["Сеть и Wi-Fi\nnetwork.rs"]
    Worker --> Sys["Диагностика и очистка\nhealth.rs · inspector.rs · diagnostics.rs · cleaner.rs · startup.rs"]
    Worker --> Wiz["Мастер настройки (0 → 100%)\nwizard.rs"]
```

### Полный реестр модулей `Exovance-Studio/src/`

| Файл | Строк | Размер | Ответственность |
|---|---:|---:|---|
| `src/gui.rs` | 7 568 | 348.0 КБ | Главный цикл `eframe`, тема Midnight Violet, фоновый worker, UAC-повышение (`elevated()`), журналы и модальные подтверждения |
| `src/power_manager.rs` | 1 883 | 77.3 КБ | Нативный менеджер схем питания Windows (PowrProf API, чтение/запись AC/DC, diff схем, экспорт/импорт `.pow`, аудит эталона) |
| `src/tweaks.rs` | 1 480 | 54.2 КБ | Наборы операций реестра (HAGS, FSO, Game Bar, Game Mode, MPO on/off, Win32PrioritySeparation, MMCSS, WU driver exclusion, Bluetooth, службы) |
| `src/registry.rs` | 1 476 | 53.7 КБ | Транзакционный слой реестра Windows, JSON-бэкапы v2, проверка обратного чтения (`verify`), `guard_target_op` (защита безопасности Windows + ремонт `wuauserv`/`BFE`) |
| `src/studio_pages.rs` | 1 452 | 61.1 КБ | Экраны «Железо», «Игры», «Вид и время» и блок проверки Windows |
| `src/gpu.rs` | 1 300 | 50.6 КБ | Обнаружение GPU NVIDIA/AMD, ключи реестра драйверов и проверка веток адаптеров |
| `src/extra_pages.rs` | 1 264 | 61.1 КБ | Экраны «Главная», «Windows», «Обслуживание», «Эксперименты», детали плана и экран Мастера настройки `0 → 100%` |
| `src/network.rs` | 1 253 | 45.7 КБ | Проводной Ethernet (NDIS / NetAdapterCx, модерация прерываний, отключение энергосбережения) и роуминг Intel Wi-Fi (`BGScan` / `BgScanDisabled`) |
| `src/inspector.rs` | 1 150 | 40.4 КБ | Read-only сбор живого снимка ПК (CPU topology, RAM, GPU, NIC, Power, драйверы подсистем, аудит категорий) |
| `src/nvidia.rs` | 963 | 40.4 КБ | Нативные вызовы `nvapi64.dll` (DRS Base Profile, Digital Vibrance, `_NV_SCALING`, VRR-проба, безопасный порядок `NvAPI_Unload` → `FreeLibrary`) |
| `src/profile.rs` | 947 | 39.0 КБ | Профиль ПК (Watchdog): сохранение слепка драйверов/настроек и обнаружение дрейфа после обновлений |
| `src/power.rs` | 881 | 37.3 КБ | Импорт, активация и откат схем `Exovance v2`, `Arsenza`, `LLC Balanced`, `LLC Ultimate` через `powercfg.exe` |
| `src/health.rs` | 774 | 29.6 КБ | Диагностика Windows 11 25H2/26H2 (DISM RU/EN, `PowerGetActualOverlayScheme`, MMAgent, Secure Boot / UEFI CA 2023, WU, античиты, часовой пояс) |
| `src/startup.rs` | 626 | 22.6 КБ | Аудит автозагрузки (HKCU/HKLM Run, папки Startup, декодирование `StartupApproved`, метки безопасности) |
| `src/launchers.rs` | 585 | 23.0 КБ | Нативная установка максимальной частоты обновления монитора (Win32 GDI `ChangeDisplaySettingsExW`) и запуск системных настроек (`ms-settings:`, `powercfg.cpl`, `services.msc`) |
| `src/ui.rs` | 545 | 20.1 КБ | Встроенный консольный TUI (`ratatui`) для режима `--tui` |
| `src/diagnostics.rs` | 533 | 21.3 КБ | Read-only экспорт диагностического отчёта JSON (`--diagnose`) без записи в систему |
| `src/cleaner.rs` | 509 | 17.1 КБ | Предпросмотр и безопасная очистка кэша шейдеров (DirectX/NVIDIA/AMD/Intel) и диска (Temp >7 дн., CrashDumps, WER, Minidump) с пропуском symlink/reparse и разделением `access_denied` / `locked_files` |
| `src/audio.rs` | 492 | 18.1 КБ | Нативный COM/WASAPI инспектор периода движка (`IAudioClient3`) и аудит/переключатель `SysFx` |
| `src/wizard.rs` | 449 | 18.3 КБ | Аппаратно-адаптивный 8-шаговый конвейер Мастера настройки (`0% → 100%`) |
| `src/nvidia/plan.rs` | 416 | 15.5 КБ | Планировщик, бэкап, применение и откат публичных DWORD-параметров NVIDIA V5 |
| `src/equipment.rs` | 369 | 14.0 КБ | Сбор списка видеоадаптеров, мониторов и аудиоустройств |
| `src/main.rs` | 341 | 11.4 КБ | Точка входа, разбор CLI-флагов (`--check`, `--diagnose`, `--demo`, `--demo-review`, `--tui`) |
| `src/host.rs` | 253 | 8.3 КБ | Системные пути System32, проверка прав администратора и UAC-перезапуск |
| `src/demo_review.rs` | 250 | 9.3 КБ | Автоматизированная съёмка 27 скриншотов UI при 100% / 150% / 200% DPI (`--demo-review`) |
| `src/model.rs` | 216 | 7.4 КБ | Модели меню, справки и санитизация строк |
| `src/llc_parity.rs` | 193 | 7.0 КБ | Регрессионные проверки соответствия ключевых пресетов |
| `src/win_sandbox.rs` | 102 | 4.1 КБ | Изолированный тест записи/отката HKCU на Windows |
| `src/bundle.rs` | 100 | 3.5 КБ | Встроенные `.pow` и `.nip` ресурсы с распаковкой без перезаписи |
| `src/review_data.rs` | 99 | 3.6 КБ | Тестовый снимок данных для `--demo --demo-review` |
| `src/prefs.rs` | 82 | 2.4 КБ | Атомарное сохранение выбранной темы и языка (`%LOCALAPPDATA%\Exovance\ui-prefs.json`) |
| `src/nvidia/ids.rs` | 82 | 3.5 КБ | Белый список публичных идентификаторов NVDRS DWORD |
| `src/journal.rs` | 75 | 3.4 КБ | Структурированное журналирование операций |
| `src/backend.rs` | 48 | 1.8 КБ | Протокол защищённой передачи запросов |

---

## 2. Крейт `EXOVANCE-RUST/` (консольная/TUI ветка)

| Файл | Размер | Назначение |
|---|---:|---|
| `EXOVANCE-RUST/src/power_manager.rs` | 65.2 КБ | Управление схемами питания Windows |
| `EXOVANCE-RUST/src/tweaks.rs` | 60.6 КБ | Пресеты реестра Windows |
| `EXOVANCE-RUST/src/registry.rs` | 34.2 КБ | Запись, бэкап и откат реестра |
| `EXOVANCE-RUST/src/network.rs` | 30.6 КБ | Сетевые пресеты Ethernet |
| `EXOVANCE-RUST/src/gpu.rs` | 29.3 КБ | Настройки видеокарт |
| `EXOVANCE-RUST/src/power.rs` | 26.6 КБ | Активация `.pow` схем |
| `EXOVANCE-RUST/src/launchers.rs` | 25.9 КБ | Системные апплеты и частота экрана |
| `EXOVANCE-RUST/src/ui.rs` | 20.7 КБ | Терминальный интерфейс `ratatui` |
| `EXOVANCE-RUST/src/main.rs` | 15.8 КБ | Точка входа CLI/TUI |
| `EXOVANCE-RUST/src/diagnostics.rs` | 11.4 КБ | Экспорт JSON-диагностики |
| `EXOVANCE-RUST/src/host.rs` | 7.6 КБ | Окружение Windows и UAC |
| `EXOVANCE-RUST/src/model.rs` | 7.2 КБ | Модели пунктов меню |
| `EXOVANCE-RUST/src/backend.rs` | 6.3 КБ | Протокол бэкенда |
| `EXOVANCE-RUST/src/bundle.rs` | 3.9 КБ | Встроенные ресурсы |
| `EXOVANCE-RUST/src/journal.rs` | 3.4 КБ | Журнал сессии |
| `EXOVANCE-RUST/build.rs` | 2.7 КБ | Сборочный скрипт манифеста |

---

## 3. Сборка и проверка `Exovance-Studio`

```powershell
cd Exovance-Studio
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

### Read-only проверка без изменения настроек ПК
```powershell
.\target\release\Exovance-Studio.exe --check
.\target\release\Exovance-Studio.exe --diagnose --diagnose-output "$env:TEMP\exovance-diag.json"
.\target\release\Exovance-Studio.exe --demo
```

## 4. Актуальный релиз
- [Exovance Studio 0.0.1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/tag/exovance-studio-v0.0.1) (Windows x64, SHA-256: `BD187CB2588BA10EE42227D78BC8E8FAB9E982A10997DDDB99D2E4A790FD802E`)
