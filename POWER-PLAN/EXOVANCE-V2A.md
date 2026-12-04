# Exovance V3 04.12.2026 — Made in Exovance

> **Быстрая установка в 1 клик (без EXE):**
> 1. Скачай [Install-Exovance-V3-04.12.2026.bat](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/raw/main/POWER-PLAN/Install-Exovance-V3-04.12.2026.bat) (внутри уже встроен весь .pow — можно скачать один файл) ИЛИ [Exovance-V3-04.12.2026.pow](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/raw/main/POWER-PLAN/Exovance-V3-04.12.2026.pow).
> 2. Дважды кликни по Install-Exovance-V3-04.12.2026.bat -> нажми **Да** в UAC -> схема сама сохранит бэкап, импортируется и сразу станет активной (ничего вводить не нужно).
`EXOVANCE-V2A.pow` содержит актуальную схему **`Exovance V3 04.12.2026`** (описание: **`Made in Exovance`**) — чистую десктопную киберспортивную схему питания Windows без «ноутбучных» компромиссов, без привязки к драйверным/опциональным GUID и с одинаковыми максимальными параметрами на **AC** и **DC**.

---

## Сравнительный отчёт: почему `Exovance V3 04.12.2026` лучше прошлых версий

Ниже приведено прямое попараметровое сравнение по бинарным дампам `.pow` и проверкам через `powercfg.exe /import` и `powrprof.dll` на 32 универсальных системных настройках Windows, влияющих на задержку пробуждения устройств, парковку ядер, DPC/IRQ и таймеры:

| План питания | Валидность `powercfg /import` на чистом ПК | Покрытие 32 параметров (AC) | Покрытие 32 параметров (DC) | Критические отличия и найденные проблемы |
| :--- | :--- | :--- | :--- | :--- |
| **Windows Balanced** (по умолчанию) | Да (системная) | ~9% (3 / 32) | ~6% (2 / 32) | Включены отключение дисплея, сон, PCIe ASPM, USB Selective Suspend, USB 3 LPM, парковка ядер, IO Coalescing, Boost != 2, Min CPU 5%. |
| **EXOVANCE v2** (`EXOVANCE.pow`) | Да (17 подгрупп, 106 ключей) | ~53% (17 / 32) | ~44% (14 / 32) | Пропущены `PCIe ASPM` (`ee12f906`), `CPMINCORES` P-ядер (`0cc5b647`), `EPP` (`36687f9e`), `Processor Duty Cycling` (`4e4450b3`), `IO Coalescing Timeout` (`c36f0eb4`), `Idle Resiliency Timer Resolution` (`c42b79aa`), `PROCTHROTTLEMAX` (`bc5038f7`), `Hibernate` (`9d7815a6`), часть параметров на DC отсутствуют (`<ABSENT>`). |
| **arsenza** (`arsenza.pow`) | **Нет** (`rc=1`, ошибка формата/диапазона) | Неполное (~12 подгрупп) | Ноутбучный троттлинг (Balanced, ASPM=2, Min CPU 5%, парковка) | `powercfg /import` отклоняет файл; нет отключений coalescing, NOPPME и LPM-настроек; на DC сбрасывает систему в энергосбережение. |
| **Прошлый EXOVANCE V2A (до 04.12)** | Отклонялся `powercfg /import` (REG_SZ + опц. GUID) | Гибрид под ноутбук | Жёсткий DC-троттлинг | Содержал `VIDEOIDLE=900` (15 мин экран), `CONSOLELOCK=60`, `SLEEP=600` на DC и драйверные GUID (`Intel Graphics`, `WLAN`, `IE`), вызывавшие `ERROR_FILE_NOT_FOUND` на десктопе без Intel iGPU / Wi-Fi. |
| **`Exovance V3 04.12.2026`** | **100% Да** (проверено автотестом под Admin на Windows CI) | **100% (32 / 32)** | **100% (32 / 32)** | 18 универсальных подгрупп (151 узел в `REGF`), валидный `REG_EXPAND_SZ` + корневой GUID, **идентичные 0-delay значения AC = DC**, без отключения экрана и сна. |

### Что конкретно улучшено и почему это даёт выигрыш
1. **+47% больше закрытых параметров задержки на AC по сравнению с `Exovance v2` (и +56% на DC):**
   - **PCI Express ASPM = `0` (Off):** убирает переход шины PCIe (видеокарта + NVMe) в энергосберегающие состояния L0s/L1 с задержкой обратного выхода.
   - **Core Parking (`0cc5b647`) = `100%` + `Min/Max CPU` = `100%`:** исключает парковку ядер и падение базовой частоты даже при резких скачках нагрузки в играх.
   - **IO Coalescing Timeout (`c36f0eb4`) = `0` + Idle Resiliency Timer (`c42b79aa`) = `0` + Deep Sleep (`d502f7ee`) = `0`:** отключает пакетирование таймеров и операций ввода-вывода, снижая разброс времени отклика планировщика.
   - **Processor Duty Cycling (`4e4450b3`) = `0` + Allow Throttle States (`3b04d4fd`) = `0`:** запрещает искусственное троттление тактовых циклов T-states.
   - **EPP (`36687f9e`) = `0` + Latency Sensitivity Hint EPP (`4b70f900`) = `0`:** требует от hardware P-states (HWP/Speed Shift) мгновенного выхода на максимум без энергосберегающего сдвига.
   - **Storage & USB:** NVMe Primary/Secondary Idle & Transition Latency Tolerance = `0`, `NVMe NOPPME = 0`, AHCI HIPM/DIPM = `0`, AHCI Adaptive = `0`, USB Selective Suspend = `0`, Hub Selective Suspend Timeout = `0`, USB 3 Link Power Management = `0`, `Setting IOC on all TDs = 1`.
   - **Interrupt Steering Mode (`2bfc24f9`) = `4` (Lock Interrupt Routing):** фиксирует маршрутизацию прерываний без постоянного перекидывания между паркуемыми ядрами (при желании переключается на любой режим `0..6` внутри `Exovance.exe`).
   - **Экран, затемнение, блокировка и сон = `0` (Никогда):** больше никаких отключений дисплея через 15 минут или засыпания.
2. **Честная техническая оговорка (без мифов о «+50 FPS»):**
   - Схемы питания не добавляют «+X% FPS» в GPU-упорных сценах, а убирают **микродёргания (stutters / 0.1% low / DPC-всплески)** и задержки пробуждения устройств/ядер (CPU C-state/P-state ramp, ASPM, USB U1/U2, NVMe APST).
   - Параметр **`IDLEDISABLE` (`5d76a2ca`)** в самом `.pow` файле оставлен **`0`**, потому что при отключённых C-states в BIOS глубокие C-states и так не используются, а на системах с авто-BIOS `IDLEDISABLE=1` может отключать часть Turbo Boost / Thermal Velocity Boost. Для тестов в **Power Scheme Manager** внутри `Exovance.exe` есть переключатель **`IDLEDISABLE 0 / 1`** в 1 клик.

---

## Как установить и откатить
1. **Через `Exovance.exe` (рекомендуется):** раздел **`Схемы питания`** -> **`Активировать Exovance V3 04.12.2026`** (автоматически сохраняет прежнюю схему, импортирует свежий файл, активирует его и удаляет старые дубликаты).
   - Дополнительно внутри `Exovance.exe` работает встроенный нативный **Power Scheme Manager (`powrprof.dll`)**: аудит активной схемы по 32 точкам, исправление всех отклонений в 1 клик, **сравнение двух схем (Diff)**, быстрые переключатели (`IDLEDISABLE`, `Interrupt Steering 0..6`) и редактор всех скрытых параметров Windows.
2. **Через `Install-Exovance-V2A.bat`:** Правый клик -> **Запуск от имени администратора** (перед импортом экспортирует резервную копию текущей схемы).
3. **Вручную в CMD от Администратора:**
   ```cmd
   powercfg /import EXOVANCE-V2A.pow
   powercfg /setactive <IMPORTED-GUID>
   ```
