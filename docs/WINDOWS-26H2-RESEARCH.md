# 🔎 Windows 11 26H2 — предварительное исследование

**Обновлено 4 декабря 2026 года.**

Microsoft указывает, что Windows 11 26H2 вышла 29 сентября 2026 года с базовой сборкой 26300. Совместимость системных твиков Exovance с клиентской Windows 11 26H2 требует проверки на этой версии. [Сведения о выпусках Windows 11](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information) · [Известные проблемы 26H2](https://learn.microsoft.com/en-us/windows/release-health/status-windows-11-26h2)

[← README](../README.md) · [Сравнение оригинала и v2](COMPARISON.md) · [Исходник v2](../Low-Latency-Corp-Menu_v2.cmd)

## Что удалось проверить

Выполнен локальный аудит существующего CMD: проверены определение ОС, ограничения по сборкам, политики QOL, список служб, работа с привилегиями и пути драйверов. Системные настройки не применялись. Windows VM и образ 26H2 в распоряжении этой проверки отсутствуют.

В Rust 0.1.4 путь к системным программам получает `GetSystemDirectoryW`, а GUID активной схемы возвращает `PowerGetActiveScheme`. На устройствах с Modern Standby Microsoft допускает сбалансированную схему и производные от неё. [GetSystemDirectoryW](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/nf-sysinfoapi-getsystemdirectoryw) · [PowerGetActiveScheme](https://learn.microsoft.com/en-us/windows/win32/api/powersetting/nf-powersetting-powergetactivescheme) · [Схемы питания](https://learn.microsoft.com/en-us/windows/win32/power/power-policy-settings)

## Карта локального аудита v2

Все ссылки ниже ведут к [существующему v2](../Low-Latency-Corp-Menu_v2.cmd); номера строк относятся к проверенной копии.

| Участок | Что подтверждено по коду | Что нужно выяснить для нового релиза |
| :--- | :--- | :--- |
| Preflight, строки 75–96 | Проверяет Windows NT, Desktop PowerShell ≥5.1 и 64-битный процесс. | Клиентская ли это Windows, версия/сборка, редакция и нативная архитектура ОС. |
| `Get-QolWindowsBuildInfo`, 10778–10795 | Читает build, UBR, DisplayVersion и ProductName; результат используется в QOL. | Надёжное соответствие версии и сборки до любого системного действия. |
| QOL-политики, 11561–11577 | Условия `build >= 22621` и `build >= 26100` не имеют верхней границы. | Больший номер сборки не подтверждает, что прежние политики поддерживаются. |
| Редакции Windows | Проверок Home/Pro/Enterprise/Education нет. | Применимость каждой политики к редакции и версии. |
| Архитектура | `Is64BitProcess` не отличает x64 от ARM64 и эмуляции. | Архитектура ОС и совместимость внешних установщиков. |
| Drivers, 12927 и далее | URL и версии зафиксированы; NVIDIA URL явно содержит `win10-win11-64bit`. | Подтверждение производителя для конкретных ОС, архитектуры и оборудования. |
| Services, 3515–3563 | Меняются `Start`, включая драйверные службы; обратный список использует заданные значения. | Зависимости нового релиза и сохранение реального исходного состояния. |
| UAC / TrustedInstaller | Auto отключает UAC; TI инициализируется до главного меню, около 12489. | Отказ на неподтверждённой ОС должен происходить до TI и изменений. |
| Auto / QOL | Изменения охватывают несколько подсистем и профилей. | Проверка отдельных действий; частичная ошибка не откатывает весь пакет. |
| Resources | В репозитории есть NVIDIA Profile Inspector и профиль NvidiaV2.nip. | Внешние файлы не становятся совместимыми от изменения названия CMD. |

Приоритетные политики для сверки: `ConfigureSearchOnTaskbarMode`, `TurnOffWindowsCopilot`, `HideRecommendedSection`, `DisableWindowsConsumerFeatures`, `AllowNewsAndInterests`. Успешная запись значения реестра не доказывает, что Windows применяет политику.

В списке отключаемых служб есть `umbus`, `CompositeBus`, `vid`, `vdrvroot`, `NdisVirtualBus`, `luafv`. Их нельзя автоматически объявить подходящими для отключения в новой версии. Аналогично `HwSchMode`, MMCSS, сетевые параметры и GPU-твики требуют проверки оборудования и драйвера.

## Официальные источники для следующей проверки

**Следующие страницы — цели будущей проверки. Их содержимое в этой сессии не прочитано и не используется как подтверждение выпуска.**

| Цель | Адрес |
| :--- | :--- |
| Версии Windows 11 и соответствующие сборки | [Windows 11 release information](https://learn.microsoft.com/en-us/windows/release-health/windows11-release-information) |
| Состояние выпусков и известные проблемы | [Windows release health](https://learn.microsoft.com/en-us/windows/release-health/) |
| Официальные объявления Windows | [Windows Experience Blog](https://blogs.windows.com/windowsexperience/) |
| Описание изменений и обновлений | [Поддержка Windows](https://support.microsoft.com/windows) |
| Поддержка политик по версии и редакции | [Policy CSP](https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-configuration-service-provider) |

Дополнительно потребуются официальные страницы производителей GPU и сетевых адаптеров для выбранных пакетов драйверов. Доступность старого URL не является доказательством совместимости с новым релизом.

## Данные системы для сопоставления

Следующая команда в Windows PowerShell только читает сведения об ОС. Она не запрашивает имя компьютера, пользователя, серийный номер или ключ продукта и не меняет настройки:

```powershell
$cv = Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion'
$os = Get-CimInstance Win32_OperatingSystem
$cpuArchitectures = @(Get-CimInstance Win32_Processor | Select-Object -ExpandProperty Architecture -Unique)
[pscustomobject]@{
    DisplayVersion = $cv.DisplayVersion
    Build          = '{0}.{1}' -f $cv.CurrentBuildNumber, $cv.UBR
    Edition        = $cv.EditionID
    CPUArchitectureCodes = $cpuArchitectures -join ','
    OSArchitecture = $os.OSArchitecture
    ProductType    = $os.ProductType
}
```

`ProductType = 1` обозначает рабочую станцию; сервер нельзя определять только по большому номеру сборки. Коды CPU: `0` — x86, `9` — x64, `12` — ARM64. Архитектуру ОС нужно отличать от разрядности процесса PowerShell. Само значение `DisplayVersion` также необходимо сверить с официальным соответствием сборки.

## Критерии адаптации

1. Подтвердить официальное название, статус, сборку и архитектуры релиза; отдельно учитывать Insider и общедоступный выпуск.
2. Проверить применимость каждой используемой политики к версии и редакции, не ограничиваясь наличием ключа реестра.
3. Добавить раннюю проверку идентичности ОС до transcript, native initialization и TrustedInstaller. Неизвестные сочетания должны оставаться в диагностическом режиме.
4. Проверить службы, драйверные пакеты, API интерфейса, Explorer, Start/Search и OneDrive; не переносить их поведение автоматически с 24H2.
5. Реализовать изменения отдельным CMD, сохранив оригинал и v2; описать исключённые или неподтверждённые действия.
6. Проверить новую логику тестами и выполнить выбранные действия в Windows VM соответствующей версии, включая повторный вход, перезагрузку и восстановление исходного состояния.

До выполнения этих условий нельзя утверждать, что весь набор настроек поддерживает 26H2. Статический разбор PowerShell в Linux не заменяет испытания Windows.

## Сохранность прежних версий

CMD-файлы в рамках исследования не изменялись. Ниже зафиксирован снимок **до последующей интеграции Device Tweaker и схемы питания в v2**; актуальные контрольные суммы выпуска находятся в [SHA256SUMS.txt](../SHA256SUMS.txt).

```text
Low-Latency-Corp-Menu_SPI_24H2_VisualizationFix.cmd
931b36ce50635e2faaa816dabc4950999f52f35be5dbf764c703a8c32440f466

Low-Latency-Corp-Menu_v2.cmd
d9544d5a604d427318204324a7802fa2424c1f3c762618983e0edee14f1da0bb
```
