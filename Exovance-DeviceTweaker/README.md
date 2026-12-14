# Exovance Device Tweaker 3.0 (.NET 10 x64 Native)

Нативное C# (`.NET 10 x64`) приложение нового поколения для точной диагностики и оптимизации прерываний (MSI / MSI-X / IRQ Affinity), **USB xHCI-контроллеров**, **RSS сетевых адаптеров** и **топологии CPU** в Windows 10/11.

## Быстрый старт (только один EXE)

Скачай **один файл** [**Exovance-DeviceTweaker.exe** (прямая загрузка v3.0.0)](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-devicetweaker-v3.0.0/Exovance-DeviceTweaker.exe) · [SHA-256](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-devicetweaker-v3.0.0/Exovance-DeviceTweaker.exe.sha256) · [Страница релиза](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/tag/exovance-devicetweaker-v3.0.0) и запусти его на своём ПК.

- **Всё уже вшито внутрь одного `.exe`**: все движки (`Core`, `Windows`, `Diagnostics`, `Optimization`, `Recovery`, `UI`) и автономный рантайм `.NET 10` — **устанавливать `.NET 10` на игровой ПК не нужно**, никакие `.dll` или `.pdb` рядом не требуются.
- **100% Pure User-Mode**: без KDU, без BYOVD, без неподписанных kernel-драйверов (полная совместимость с HVCI / Core Isolation и античитами).
- Без прав администратора запускается в безопасном режиме **Read-Only** (полная диагностика CPU, xHCI, USB-портов, Raw Input и сети). Для записи изменений предусмотрена кнопка **«Elevate as Admin»**.

## Ключевые возможности

1. **CPU Topology Engine** (`GetSystemCpuSetInformation` + `GetLogicalProcessorInformationEx`)
   - Точное определение `P-Core / Ring-E / LP-E`, `SMT/HT`, `AMD Dual-CCD / Multi-CCD / 3D V-Cache`, `Multi-Group (>64T)` и именованный XML-парсер `CPPC (Event ID 55)`.
   - Интерактивная **Карта ядер (Core Map)** с мгновенной детекцией прямых коллизий, **SMT-коллизий на одном физическом ядре**, загрузки `CPU 0`, загрязнения 3D V-Cache CCD и ловушек LP-E + визуальное сравнение `Live` vs `Standard` vs `Compact`.
2. **Глубокий xHCI & USB Device Mapping Engine**
   - Классификация контроллеров строго по `(VID, DID, PCI BDF)` на `CPU-Direct`, `Chipset PCH`, `Thunderbolt / USB4`, `Discrete PCIe` и `Virtual`.
   - Живой опрос портов через `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX` + `EX_V2` (`USB 3.2 20G/10G/5G`, `USB 2.0 480M`, `USB 1.1 12M`, детекция даунгрейда скорости).
   - 4-уровневый резолвер реальных названий и ролей композитных USB-устройств (`DEVPKEY_Device_BusReportedDeviceDesc` + дочерние `HID`/`Audio`/`Camera` узлы + `iProduct`/`bInterval`): показывает реальные мыши, клавиатуры, микрофоны, наушники и камеры вместо «Составное USB устройство».
   - Поиск свободного `CPU-Direct` контроллера и аудит конкуренции мыши 2K–8K Hz с аудио/камерой/накопителями на одном xHCI.
3. **Raw Input Worker (125–8000 Hz)**
   - Выделенный фоновый поток (`HWND_MESSAGE` + `GetRawInputBuffer`) с точной привязкой `hDevice → HID → xHCI`, разделением пакетных интервалов на 2K–8K Hz и фильтрацией нулевых дельт.
4. **Network & Driver Awareness + Встроенный редактор RSS**
   - PE-анализ импортов `.sys` (надёжно определяет `NetAdapterCx`, включая мод-драйверы Realtek, и `NDIS 6.x`).
   - Сравнение реестра RSS с живым CIM `MSFT_NetAdapterRssSettingData (Source=2)` + предупреждение об отсутствии `*RSSProfile=4` на гибридных CPU Windows 11.
   - Строгая read-only изоляция виртуальных адаптеров (WireGuard, Wintun, VPN, Hyper-V).
5. **Безопасность и транзакционный откат (`PlanDiff + TransactionalApplier`)**
   - Перед каждой записью открывается окно **PlanDiff Preview** (`Current → Proposed`, `0` записей при совпадении).
   - Автобэкап JSON, pre-write stale-check, readback-проверка и автоматический обратный откат всех затронутых устройств при любой ошибке записи.
6. **Интерфейс нового поколения (`PerMonitorV2`, RU / EN)**
   - 100% кастомные тёмные элементы (без белых Win32-компонентов), тёмный заголовок и скроллбары Windows 11, 1-HWND вертикальная 2-колоночная сетка ядер и 2 встроенные цветовые темы (**Royal Carbon & Champagne Gold** и **Cobalt & Molten Amber**).

## Сборка из исходников (`.NET 10 SDK`)

```powershell
# Модульные тесты (read-only, 0 записей в систему)
dotnet test Exovance-DeviceTweaker/src/Exovance.sln

# Сборка одного автономного EXE без .pdb
dotnet publish Exovance-DeviceTweaker/src/Exovance.UI/Exovance.UI.csproj `
  -c Release -r win-x64 --self-contained true `
  -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true `
  -p:EnableCompressionInSingleFile=true -p:DebugType=none -p:DebugSymbols=false
```
