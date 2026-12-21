# src/nvidia/plan.rs

Разбор встроенного V5, исключения, снимок до записи, контроль чтения, возврат к значениям драйвера.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Входящие явные связи** · src/nvidia.rs (1)

**Требуют проверки** · src/nvidia.rs (14)

## Действия

- Железо · «Профиль LLC» · «Применить» — Частично
- Железо · Копия NVIDIA — Studio

## Пройденные тесты этого файла

- ‘nvidia::plan::tests::v5_disk_backup_distinguishes_explicit_zero_and_default’
- ‘nvidia::plan::tests::v5_whitelist_and_user_preferences’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### plan.rs · [src/nvidia/plan.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L1)

`src_nvidia_plan` · группа 4


### NIP · [src/nvidia/plan.rs:12](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L12)

`src_nvidia_plan_nip` · группа 4


### PENDING · [src/nvidia/plan.rs:13](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L13)

`src_nvidia_plan_pending` · группа 4


### POWER · [src/nvidia/plan.rs:14](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L14)

`src_nvidia_plan_power` · группа 4


### CACHE · [src/nvidia/plan.rs:15](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L15)

`src_nvidia_plan_cache` · группа 4


### SYNC · [src/nvidia/plan.rs:16](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L16)

`src_nvidia_plan_sync` · группа 4


### between() · [src/nvidia/plan.rs:25](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L25)

`src_nvidia_plan_between` · группа 4

- ← calls · profile() · src/nvidia/plan.rs L29

### profile() · [src/nvidia/plan.rs:29](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L29)

`src_nvidia_plan_profile` · группа 4

- → calls · between() · src/nvidia/plan.rs L25
- ← calls · v5_disk_backup_distinguishes_explicit_zero_and_default() · src/nvidia/plan.rs L366
- ← calls · v5_whitelist_and_user_preferences() · src/nvidia/plan.rs L337
- ← calls · session() · src/nvidia.rs L224
- → ?references · NvidiaAudit · src/nvidia.rs L16
- → ?calls · inspect() · src/nvidia.rs L62

### Change · [src/nvidia/plan.rs:100](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L100)

`src_nvidia_plan_change` · группа 4

- ← references · Backup · src/nvidia/plan.rs L108
- ← references · diff() · src/nvidia/plan.rs L112

### Backup · [src/nvidia/plan.rs:108](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L108)

`src_nvidia_plan_backup` · группа 4

- → references · Change · src/nvidia/plan.rs L100
- → method · .load() · src/nvidia/plan.rs L135
- → method · .save() · src/nvidia/plan.rs L147
- → method · .inverse() · src/nvidia/plan.rs L156

### diff() · [src/nvidia/plan.rs:112](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L112)

`src_nvidia_plan_diff` · группа 4

- ← calls · execute() · src/nvidia/plan.rs L246
- ← calls · v5_disk_backup_distinguishes_explicit_zero_and_default() · src/nvidia/plan.rs L366
- ← calls · v5_whitelist_and_user_preferences() · src/nvidia/plan.rs L337
- → references · Change · src/nvidia/plan.rs L100
- → ?references · NvidiaAudit · src/nvidia.rs L16

### guard() · [src/nvidia/plan.rs:127](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L127)

`src_nvidia_plan_guard` · группа 4

- ← calls · execute() · src/nvidia/plan.rs L246
- ← calls · persist() · src/nvidia/plan.rs L321
- → ?references · NvidiaAudit · src/nvidia.rs L16
- ← ?calls · v5_disk_backup_distinguishes_explicit_zero_and_default() · src/nvidia/plan.rs L366

### .load() · [src/nvidia/plan.rs:135](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L135)

`src_nvidia_plan_backup_load` · группа 4

- ← calls · execute() · src/nvidia/plan.rs L246
- ← calls · restore_plan() · src/nvidia/plan.rs L202
- ← calls · v5_disk_backup_distinguishes_explicit_zero_and_default() · src/nvidia/plan.rs L366
- ← method · Backup · src/nvidia/plan.rs L108
- ← ?calls · session() · src/nvidia.rs L224

### .save() · [src/nvidia/plan.rs:147](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L147)

`src_nvidia_plan_backup_save` · группа 4

- ← calls · execute() · src/nvidia/plan.rs L246
- ← calls · v5_disk_backup_distinguishes_explicit_zero_and_default() · src/nvidia/plan.rs L366
- ← method · Backup · src/nvidia/plan.rs L108
- ← ?calls · session() · src/nvidia.rs L224

### .inverse() · [src/nvidia/plan.rs:156](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L156)

`src_nvidia_plan_backup_inverse` · группа 4

- ← calls · execute() · src/nvidia/plan.rs L246
- ← calls · restore_plan() · src/nvidia/plan.rs L202
- ← calls · v5_disk_backup_distinguishes_explicit_zero_and_default() · src/nvidia/plan.rs L366
- ← method · Backup · src/nvidia/plan.rs L108
- → ?references · NvidiaAudit · src/nvidia.rs L16

### restore_plan() · [src/nvidia/plan.rs:202](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L202)

`src_nvidia_plan_restore_plan` · группа 4

- → calls · .inverse() · src/nvidia/plan.rs L156
- → calls · .load() · src/nvidia/plan.rs L135
- → calls · live() · src/nvidia/plan.rs L206
- → ?references · NvidiaAudit · src/nvidia.rs L16
- ← ?calls · v5_disk_backup_distinguishes_explicit_zero_and_default() · src/nvidia/plan.rs L366

### live() · [src/nvidia/plan.rs:206](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L206)

`src_nvidia_plan_live` · группа 4

- ← calls · execute() · src/nvidia/plan.rs L246
- ← calls · restore_plan() · src/nvidia/plan.rs L202
- → ?references · NvidiaAudit · src/nvidia.rs L16

### verify() · [src/nvidia/plan.rs:213](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L213)

`src_nvidia_plan_verify` · группа 4

- ← calls · execute() · src/nvidia/plan.rs L246
- ← calls · v5_disk_backup_distinguishes_explicit_zero_and_default() · src/nvidia/plan.rs L366
- → ?references · NvidiaAudit · src/nvidia.rs L16

### apply_v5() · [src/nvidia/plan.rs:239](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L239)

`src_nvidia_plan_apply_v5` · группа 4

- → calls · execute() · src/nvidia/plan.rs L246
- → ?references · NvidiaAudit · src/nvidia.rs L16
- ← ?calls · v5_no_api_does_not_create_backup() · src/nvidia/plan.rs L408

### restore_v5() · [src/nvidia/plan.rs:242](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L242)

`src_nvidia_plan_restore_v5` · группа 4

- → calls · execute() · src/nvidia/plan.rs L246
- → ?references · NvidiaAudit · src/nvidia.rs L16
- ← ?calls · v5_no_api_does_not_create_backup() · src/nvidia/plan.rs L408

### execute() · [src/nvidia/plan.rs:246](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L246)

`src_nvidia_plan_execute` · группа 4

- ← calls · apply_v5() · src/nvidia/plan.rs L239
- → calls · live() · src/nvidia/plan.rs L206
- → calls · .load() · src/nvidia/plan.rs L135
- → calls · diff() · src/nvidia/plan.rs L112
- → calls · .inverse() · src/nvidia/plan.rs L156
- → calls · guard() · src/nvidia/plan.rs L127
- → calls · .save() · src/nvidia/plan.rs L147
- → calls · persist() · src/nvidia/plan.rs L321
- → calls · verify() · src/nvidia/plan.rs L213
- ← calls · restore_v5() · src/nvidia/plan.rs L242
- → ?references · NvidiaAudit · src/nvidia.rs L16

### persist() · [src/nvidia/plan.rs:321](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L321)

`src_nvidia_plan_persist` · группа 4

- ← calls · execute() · src/nvidia/plan.rs L246
- → calls · guard() · src/nvidia/plan.rs L127
- → ?references · NvidiaAudit · src/nvidia.rs L16

### v5_whitelist_and_user_preferences() · [src/nvidia/plan.rs:337](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L337)

`src_nvidia_plan_v5_whitelist_and_user_preferences` · группа 4

- → calls · profile() · src/nvidia/plan.rs L29
- → calls · diff() · src/nvidia/plan.rs L112

### v5_disk_backup_distinguishes_explicit_zero_and_default() · [src/nvidia/plan.rs:366](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L366)

`src_nvidia_plan_v5_disk_backup_distinguishes_explicit_zero_and_default` · группа 4

- → calls · profile() · src/nvidia/plan.rs L29
- → calls · diff() · src/nvidia/plan.rs L112
- → calls · .save() · src/nvidia/plan.rs L147
- → calls · .load() · src/nvidia/plan.rs L135
- → calls · verify() · src/nvidia/plan.rs L213
- → calls · .inverse() · src/nvidia/plan.rs L156
- → ?calls · restore_plan() · src/nvidia/plan.rs L202
- → ?calls · guard() · src/nvidia/plan.rs L127

### v5_no_api_does_not_create_backup() · [src/nvidia/plan.rs:408](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia/plan.rs#L408)

`src_nvidia_plan_v5_no_api_does_not_create_backup` · группа 4

- → ?calls · apply_v5() · src/nvidia/plan.rs L239
- → ?calls · restore_v5() · src/nvidia/plan.rs L242
