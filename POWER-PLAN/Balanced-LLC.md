# Balanced (LLC) для стационарного ПК

Схема воспроизводит пять настроек для ПК из `Configuration/Core/System/Power.yml` пакета **LLC Playbook 1.0**. Скрипт создаёт копию штатной «Сбалансированной» схемы на твоей Windows. Остальные параметры берутся из этой копии, включая настройки питания от батареи.

| Настройка от сети | Значение |
| --- | ---: |
| Политика повышения производительности CPU (`PERFINCPOL`) | `2` |
| Политика снижения производительности CPU (`PERFDECPOL`) | `1` |
| Минимум незапаркованных ядер (`CPMINCORES`) | `50%` |
| Минимум для второго класса ядер (`CPMINCORES1`) | `100%` |
| Энергосбережение линии PCIe (`ASPM`) | `0` |

## Активация

- **В Exovance.exe** открой «Схемы питания» → «Активировать Balanced (LLC)». Новая схема станет активной после сохранения резервной копии в папке журнала.
- **Отдельно** скачай `Install-Balanced-LLC.bat`, открой двойным кликом и подтверди UAC. Установщик сохранит прежнюю схему в `%LOCALAPPDATA%\Exovance\power-backups`.

Первый запуск создаёт копию штатной схемы. При повторном запуске Exovance и BAT используют один и тот же GUID, чтобы переключаться на уже созданную схему.

[Скачать Install-Balanced-LLC.bat](https://raw.githubusercontent.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/main/POWER-PLAN/Install-Balanced-LLC.bat) · [Справка Microsoft по powercfg](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)
