# Exovance Device Tweaker 0.0.4 (.NET 10 x64)

Исходники автономного приложения для Windows. [Описание, снимки экрана и журнал изменений](../README.md).

- `Exovance.UI` — интерфейс WinForms с PerMonitorV2, выбором языка и темы.
- `Exovance.Diagnostics` — топология CPU и USB, Raw Input, анализ сетевых драйверов и экспорт отчётов.
- `Exovance.Core` и `Exovance.Windows` — модели данных, проверка параметров и вызовы Windows API.
- `Exovance.Optimization` и `Exovance.Recovery` — планы изменений, резервные копии, проверка записи и откат.
- `Exovance.Tests` — автоматические тесты. Для их запуска нужен .NET 10 SDK под Windows.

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

В Windows с правами администратора переменная среды `EXOVANCE_TEST_ETW=1` включает дополнительный тест сбора реальных событий ISR/DPC на 10 секунд. По умолчанию проверяется обработка синтетических событий без запуска трассировки. Для ETW используется [Microsoft TraceEvent](https://github.com/microsoft/perfview) под лицензией MIT.

## Готовый EXE (GitHub Release)

Скачать [Exovance-DeviceTweaker.exe (v0.0.4)](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/releases/download/exovance-devicetweaker-v0.0.4/Exovance-DeviceTweaker.exe)

В 0.0.4 проверка ReservedCpuSets находится в `Exovance.Core/ReservedCpuSetsModels.cs`. Источники топологии Windows сверяются в `WindowsCpuTopologyProvider`. При выполнении тестов реальные изменения реестра не требуются. Флаг `EXOVANCE_TEST_ETW=1` включает десятисекундную трассировку на Windows.
