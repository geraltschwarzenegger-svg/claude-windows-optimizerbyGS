# Авторы и используемые компоненты

**Exovance Device Tweaker v2** — самостоятельный инструмент диагностики и безопасной user-mode настройки прерываний, USB-подсистемы и питания устройств для Windows 10/11 (x64).

Репозиторий проекта: [geraltschwarzenegger-svg/claude-windows-optimizerbyGS](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS)

---

## Компоненты Exovance

- **Основное приложение (`Exovance-DeviceTweaker-v2.ps1`)** — графический интерфейс WinForms (`Obsidian & Electric Cyan`, адаптивный DPI 100%–175%, переключение `EN / RU`), планировщик распределения ядер для процессоров Intel и AMD, USB-инспектор портов и хабов (`USB MAP`), тест частоты опроса мыши/клавиатуры (`POLLING TEST`), read-only диагностика (`AUTO AUDIT`), предпросмотр изменений (`Plan Preview`), живой мониторинг IRQ (`PnpManager`), управление `Power Saving` (WMI) и `Mouse Throttle` (Windows 11).
- **Ядро логики и логирования (`Exovance.Core.ps1`)** — безопасная работа с 64-битными масками affinity (`UInt64`), планировщик и откат NDIS RSS, защита виртуальных сетевых адаптеров, структурированное логирование сеансов (`logging.txt`, `report.txt`, `events.jsonl`).
- **Лаунчер (`RUN-EXOVANCE-V2.bat`)** — запуск через нативный 64-битный Windows PowerShell 5.1, проверка целостности файлов, автоматический запрос прав администратора (UAC) и диагностические ключи `/check`, `/nologs`, `/debug`, `/help`.
- **Графика (`Exovance.ico`)** — фирменный значок Exovance (набор размеров 16, 20, 24, 32, 48, 64 и 256 px).

---

## Открытые базы, шрифты и системные API

- **PCI IDs (`pci.ids`)** — открытая база идентификаторов PCI/PCIe устройств [The PCI ID Repository](https://pci-ids.ucw.cz/) (лицензия BSD / GPL, заголовок и уведомления базы сохранены внутри файла `pci.ids`). Используется для отображения читаемых названий контроллеров и вендоров.
- **Шрифт `CPMono_v07 Plain`** — встроенный моноширинный шрифт (© 2009 Tino Meinert, `liquitype.com`). Двоичные данные и встроенное уведомление об авторстве сохранены без изменений.
- **Системные API Windows (100% User-Mode):**
  - `kernel32.dll` — чтение топологии CPU, кэшей L3 и классов эффективности ядер (`GetLogicalProcessorInformationEx`, `GetActiveProcessorGroupCount`).
  - `cfgmgr32.dll` — определение аппаратной поддержки PCI MSI/MSI-X (`DEVPKEY_PciDevice_InterruptSupport`, `DEVPKEY_PciDevice_InterruptMessageMaximum`).
  - `user32.dll` — живой замер частоты опроса периферии через Win32 Raw Input (`WM_INPUT`) и `QueryPerformanceCounter`.
  - `powrprof.dll` — определение форм-фактора системы (`Desktop` / `Laptop`) и активной схемы питания.
  - `root\WMI` (`MSPower_DeviceEnable`) — чтение и запись состояния энергосбережения PCIe-устройств с верификацией значения.
  - Реестр Windows (`HKLM\HARDWARE\RESOURCEMAP\PnP Manager\PnpManager`, `HKCU\Control Panel\Mouse\RawMouseThrottleDuration`, ветки `Interrupt Management` и NDIS RSS).

---

## Принципы безопасности

- Не использует драйверы ядра, неподписанные модули и уязвимые прокси-драйверы (BYOVD).
- Полностью совместим с **Windows HVCI (Целостность памяти)**, **FACEIT AC**, **Riot Vanguard**, **Easy Anti-Cheat** и **BattlEye**.
- Все права на сторонние торговые марки и базы данных принадлежат их соответствующим правообладателям.
