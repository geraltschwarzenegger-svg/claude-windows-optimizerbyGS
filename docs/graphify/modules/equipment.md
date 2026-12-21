# src/equipment.rs

EnumDisplayDevices, режимы, активные выходы и имена аудиоустройств. Наличие адаптера и возможность записи проверяются отдельно.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/registry.rs (5), src/launchers.rs (2)

**Входящие явные связи** · src/inspector.rs (1)

**Требуют проверки** · src/inspector.rs (1)

## Действия

- Железо · Модель NVIDIA · «Переустановить / Обновить драйвер / Собрать и поставить» — Частично
- Железо · Драйвер Radeon · «Установить / Открыть amd.com» — Частично

## Пройденные тесты этого файла

- ‘equipment::tests::active_audio_is_separated_and_unreadable_is_not_inactive’
- ‘equipment::tests::current_resolution_excludes_interlaced_and_lower_resolution_rates’
- ‘equipment::tests::ryzen_igpu_unknown_version_is_not_a_basic_driver’
- ‘equipment::tests::separate_display_heads_share_a_gpu_but_not_across_adapters’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### equipment.rs · [src/equipment.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L1)

`src_equipment` · группа 3


### Equipment · [src/equipment.rs:6](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L6)

`src_equipment_equipment` · группа 3

- → references · Monitor · src/equipment.rs L15
- → references · Graphics · src/equipment.rs L29
- ← references · audio() · src/equipment.rs L89
- ← references · displays() · src/equipment.rs L211
- ← references · scan() · src/equipment.rs L37
- ← ?references · FullPcSnapshot · src/inspector.rs L220

### Monitor · [src/equipment.rs:15](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L15)

`src_equipment_monitor` · группа 3

- ← references · Equipment · src/equipment.rs L6
- ← references · update_rate() · src/equipment.rs L158

### Graphics · [src/equipment.rs:29](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L29)

`src_equipment_graphics` · группа 3

- ← references · Equipment · src/equipment.rs L6
- ← references · graphics() · src/equipment.rs L131

### scan() · [src/equipment.rs:37](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L37)

`src_equipment_scan` · группа 3

- → calls · displays() · src/equipment.rs L211
- → calls · audio() · src/equipment.rs L89
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → references · Equipment · src/equipment.rs L6

### AUDIO · [src/equipment.rs:55](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L55)

`src_equipment_audio_1ab8ed` · группа 3


### FRIENDLY · [src/equipment.rs:56](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L56)

`src_equipment_friendly` · группа 3


### DESC · [src/equipment.rs:57](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L57)

`src_equipment_desc` · группа 3


### string() · [src/equipment.rs:59](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L59)

`src_equipment_string` · группа 3

- ← calls · endpoint() · src/equipment.rs L74
- ← calls · graphics() · src/equipment.rs L131
- → references · RegStore · src/registry.rs L206

### endpoint() · [src/equipment.rs:74](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L74)

`src_equipment_endpoint` · группа 3

- ← calls · audio() · src/equipment.rs L89
- → calls · string() · src/equipment.rs L59
- → references · RegStore · src/registry.rs L206

### audio() · [src/equipment.rs:89](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L89)

`src_equipment_audio_a06a49` · группа 3

- ← calls · active_audio_is_separated_and_unreadable_is_not_inactive() · src/equipment.rs L322
- → calls · endpoint() · src/equipment.rs L74
- ← calls · scan() · src/equipment.rs L37
- → references · Equipment · src/equipment.rs L6
- → references · RegStore · src/registry.rs L206

### adapter_id() · [src/equipment.rs:114](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L114)

`src_equipment_adapter_id` · группа 3

- ← calls · displays() · src/equipment.rs L211
- ← calls · separate_display_heads_share_a_gpu_but_not_across_adapters() · src/equipment.rs L353

### graphics() · [src/equipment.rs:131](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L131)

`src_equipment_graphics_85bf98` · группа 3

- ← calls · displays() · src/equipment.rs L211
- → calls · string() · src/equipment.rs L59
- ← calls · ryzen_igpu_unknown_version_is_not_a_basic_driver() · src/equipment.rs L370
- → references · RegStore · src/registry.rs L206
- → references · Graphics · src/equipment.rs L29

### update_rate() · [src/equipment.rs:158](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L158)

`src_equipment_update_rate` · группа 3

- ← calls · current_resolution_excludes_interlaced_and_lower_resolution_rates() · src/equipment.rs L297
- ← calls · displays() · src/equipment.rs L211
- → references · Monitor · src/equipment.rs L15
- → references · DisplayMode · src/launchers.rs L9

### text() · [src/equipment.rs:180](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L180)

`src_equipment_text` · группа 3

- ← calls · displays() · src/equipment.rs L211

### device() · [src/equipment.rs:185](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L185)

`src_equipment_device` · группа 3

- ← calls · displays() · src/equipment.rs L211
- → references · DISPLAY_DEVICEW · внешний символ

### mode() · [src/equipment.rs:194](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L194)

`src_equipment_mode` · группа 3

- ← calls · displays() · src/equipment.rs L211
- → references · DisplayMode · src/launchers.rs L9
- → references · DISPLAY_DEVICEW · внешний символ

### displays() · [src/equipment.rs:211](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L211)

`src_equipment_displays` · группа 3

- → calls · device() · src/equipment.rs L185
- → calls · text() · src/equipment.rs L180
- → calls · adapter_id() · src/equipment.rs L114
- → calls · graphics() · src/equipment.rs L131
- → calls · mode() · src/equipment.rs L194
- → calls · update_rate() · src/equipment.rs L158
- ← calls · scan() · src/equipment.rs L37
- → references · Equipment · src/equipment.rs L6
- → references · RegStore · src/registry.rs L206

### current_resolution_excludes_interlaced_and_lower_resolution_rates() · [src/equipment.rs:297](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L297)

`src_equipment_current_resolution_excludes_interlaced_and_lower_resolution_rates` · группа 3

- → calls · update_rate() · src/equipment.rs L158

### active_audio_is_separated_and_unreadable_is_not_inactive() · [src/equipment.rs:322](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L322)

`src_equipment_active_audio_is_separated_and_unreadable_is_not_inactive` · группа 3

- → calls · audio() · src/equipment.rs L89

### separate_display_heads_share_a_gpu_but_not_across_adapters() · [src/equipment.rs:353](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L353)

`src_equipment_separate_display_heads_share_a_gpu_but_not_across_adapters` · группа 3

- → calls · adapter_id() · src/equipment.rs L114

### ryzen_igpu_unknown_version_is_not_a_basic_driver() · [src/equipment.rs:370](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/equipment.rs#L370)

`src_equipment_ryzen_igpu_unknown_version_is_not_a_basic_driver` · группа 3

- → calls · graphics() · src/equipment.rs L131
