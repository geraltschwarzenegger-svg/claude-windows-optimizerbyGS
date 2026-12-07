# Balanced (LLC) для стационарного ПК

Схема воспроизводит пять настроек для ПК из `Configuration/Core/System/Power.yml` пакета **LLC Playbook 1.0**. Скрипт создаёт копию штатной «Сбалансированной» схемы на твоей Windows. Остальные параметры берутся из этой копии, включая настройки питания от батареи.

| Настройка от сети | Значение |
| --- | ---: |
| Политика повышения производительности CPU (`PERFINCPOL`) | `2` |
| Политика снижения производительности CPU (`PERFDECPOL`) | `1` |
| Минимум незапаркованных ядер (`CPMINCORES`) | `50%` |
| Минимум для второго класса ядер (`CPMINCORES1`) | `100%` |
| Энергосбережение линии PCIe (`ASPM`) | `0` |

Каждый запуск создаёт новую схему с отдельным GUID. Из PowerShell от имени администратора, в папке со скриптом, выполни:

```powershell
.\Balanced-LLC-Desktop.ps1
```

Созданную схему можно выбрать в «Электропитании» Windows. Для создания и активации за один запуск передай `-Activate`:

```powershell
.\Balanced-LLC-Desktop.ps1 -Activate
```

[Скрипт Balanced-LLC-Desktop.ps1](Balanced-LLC-Desktop.ps1) · [Справка Microsoft по powercfg](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/powercfg-command-line-options)
