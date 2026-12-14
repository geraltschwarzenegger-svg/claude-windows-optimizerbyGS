# Exovance Device Tweaker 3.0 (.NET 10 x64 Native)

Чистая C# (`.NET 10 LTS`, `win-x64`) реализация следующего поколения **Exovance Device Tweaker** в папке `Exovance-DeviceTweaker/src/`.

- **100% Pure User-Mode**: без KDU, без BYOVD, без неподписанных/уязвимых kernel-драйверов.
- **Native PerMonitorV2 DPI**: `HighDpiMode.PerMonitorV2` + централизованный `DpiTheme` кэш + кастомная 1-HWND сетка ядер (`CpuAffinityGridControl`) с полной поддержкой клавиатуры и UIA (`AccessibleObject`).
- **4 флагманских движка**:
  1. `CPU Topology Engine` (`GetSystemCpuSetInformation` + `GetLogicalProcessorInformationEx`, P/Ring-E/LP-E, AMD Multi-CCD/V-Cache, именованный CPPC XML, Multi-Group).
  2. `Deep xHCI & USB Mapping Engine` (`(VID, DID, BDF)` классификация без коллизий, `IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX_V2` для детекции даунгрейда скорости, аудит конкуренции/перегрузки xHCI, поиск свободных CPU-Direct контроллеров, честная user-mode граница для IMOD).
  3. `Raw Input Worker` (фоновый поток, пакетное чтение `GetRawInputBuffer`, честные интервалы на 2K–8K Hz, привязка `hDevice → HID → xHCI`).
  4. `Driver Awareness Engine` (PE-анализ импортов `.sys` для распознавания NetAdapterCx включая мод-драйверы Realtek, чтение живого CIM `MSFT_NetAdapterRssSettingData (Source=2)`, изоляция WireGuard/VPN).
- **Единый планировщик (`Standard` / `Compact` / `Custom`) + `PlanDiff` + Транзакционный откат (`TransactionalApplier`)**.

## Сборка и тесты

```powershell
# Все модульные тесты (read-only, 0 записей в систему)
dotnet test Exovance-DeviceTweaker/src/Exovance.sln

# Автономный однофайловый EXE (не требует установленного .NET 10 на игровом ПК!)
dotnet publish Exovance-DeviceTweaker/src/Exovance.UI/Exovance.UI.csproj `
  -c Release -r win-x64 --self-contained true `
  -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true `
  -p:EnableCompressionInSingleFile=true -p:DebugType=none -p:DebugSymbols=false
```

## Готовый EXE (GitHub Release)

Скачать автономный однофайловый EXE: [Exovance-DeviceTweaker.exe (v3.0.0)](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-devicetweaker-v3.0.0/Exovance-DeviceTweaker.exe)
