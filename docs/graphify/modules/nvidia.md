# src/nvidia.rs

Загрузка системной nvapi64.dll, интерфейсы DRS, чтение профиля и контролируемая запись.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/host.rs (1), src/nvidia/plan.rs (1)

**Входящие явные связи** · src/inspector.rs (1)

**Требуют проверки** · src/nvidia/plan.rs (14), src/gui.rs (3), src/inspector.rs (1), src/registry.rs (1)

## Действия

- Железо · «Профиль LLC» · «Применить» — Частично

## Пройденные тесты этого файла

- ‘nvidia::tests::desktop_reference_matches_only_selected_dwords’
- ‘nvidia::tests::missing_drs_settings_are_never_counted_as_zeroes’
- ‘nvidia::tests::selected_reference_matches_the_shipped_nip’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### nvidia.rs · [src/nvidia.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L1)

`src_nvidia` · группа 4


### NvidiaAudit · [src/nvidia.rs:16](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L16)

`src_nvidia_nvidiaaudit` · группа 4

- → references · Setting · src/nvidia.rs L30
- ← references · session() · src/nvidia.rs L224
- ← references · inspect() · src/nvidia.rs L62
- ← references · scan() · src/nvidia.rs L126
- ← ?references · persist() · src/nvidia/plan.rs L321
- ← ?references · FullPcSnapshot · src/inspector.rs L220
- ← ?references · ExovanceGuiApp · src/gui.rs L266
- ← ?references · WorkerCommand · src/gui.rs L145
- ← ?references · WorkerEvent · src/gui.rs L247
- ← ?references · .inverse() · src/nvidia/plan.rs L156
- ← ?references · live() · src/nvidia/plan.rs L206
- ← ?references · restore_plan() · src/nvidia/plan.rs L202
- ← ?references · apply_v5() · src/nvidia/plan.rs L239
- ← ?references · diff() · src/nvidia/plan.rs L112
- ← ?references · execute() · src/nvidia/plan.rs L246
- ← ?references · guard() · src/nvidia/plan.rs L127
- ← ?references · restore_v5() · src/nvidia/plan.rs L242
- ← ?references · verify() · src/nvidia/plan.rs L213
- ← ?references · profile() · src/nvidia/plan.rs L29

### Setting · [src/nvidia.rs:30](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L30)

`src_nvidia_setting` · группа 4

- ← references · NvidiaAudit · src/nvidia.rs L16

### TARGETS · [src/nvidia.rs:43](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L43)

`src_nvidia_targets` · группа 4


### value() · [src/nvidia.rs:54](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L54)

`src_nvidia_value` · группа 4

- ← calls · inspect() · src/nvidia.rs L62

### inspect() · [src/nvidia.rs:62](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L62)

`src_nvidia_inspect` · группа 4

- ← calls · desktop_reference_matches_only_selected_dwords() · src/nvidia.rs L370
- → calls · value() · src/nvidia.rs L54
- ← calls · missing_drs_settings_are_never_counted_as_zeroes() · src/nvidia.rs L379
- → references · NvidiaAudit · src/nvidia.rs L16
- ← ?calls · profile() · src/nvidia/plan.rs L29

### scan() · [src/nvidia.rs:126](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L126)

`src_nvidia_scan` · группа 4

- ← calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · session() · src/nvidia.rs L224
- → references · NvidiaAudit · src/nvidia.rs L16

### Handle · [src/nvidia.rs:147](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L147)

`src_nvidia_handle` · группа 4

- ← references · Library · src/nvidia.rs L180
- ← references · Session · src/nvidia.rs L200
- ← references · FreeLibrary() · src/nvidia.rs L159
- ← references · GetProcAddress() · src/nvidia.rs L158
- ← references · LoadLibraryExW() · src/nvidia.rs L157

### Query · [src/nvidia.rs:148](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L148)

`src_nvidia_query` · группа 4


### Init · [src/nvidia.rs:149](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L149)

`src_nvidia_init` · группа 4

- ← references · Driver · src/nvidia.rs L190

### Create · [src/nvidia.rs:150](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L150)

`src_nvidia_create` · группа 4


### SessionFn · [src/nvidia.rs:151](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L151)

`src_nvidia_sessionfn` · группа 4

- ← references · Session · src/nvidia.rs L200

### Profile · [src/nvidia.rs:152](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L152)

`src_nvidia_profile` · группа 4


### Get · [src/nvidia.rs:153](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L153)

`src_nvidia_get` · группа 4


### LoadLibraryExW() · [src/nvidia.rs:157](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L157)

`src_nvidia_loadlibraryexw` · группа 4

- ← calls · session() · src/nvidia.rs L224
- → references · Handle · src/nvidia.rs L147

### GetProcAddress() · [src/nvidia.rs:158](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L158)

`src_nvidia_getprocaddress` · группа 4

- ← calls · session() · src/nvidia.rs L224
- → references · Handle · src/nvidia.rs L147

### FreeLibrary() · [src/nvidia.rs:159](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L159)

`src_nvidia_freelibrary` · группа 4

- ← calls · .drop() · src/nvidia.rs L182
- → references · Handle · src/nvidia.rs L147

### DrsSetting · [src/nvidia.rs:165](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L165)

`src_nvidia_drssetting` · группа 4


### Library · [src/nvidia.rs:180](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L180)

`src_nvidia_library` · группа 4

- ← references · session() · src/nvidia.rs L224
- → references · Handle · src/nvidia.rs L147
- → method · .drop() · src/nvidia.rs L182

### .drop() · [src/nvidia.rs:182](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L182)

`src_nvidia_library_drop` · группа 4

- → calls · FreeLibrary() · src/nvidia.rs L159
- ← method · Library · src/nvidia.rs L180

### Driver · [src/nvidia.rs:190](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L190)

`src_nvidia_driver` · группа 4

- ← references · session() · src/nvidia.rs L224
- → references · Init · src/nvidia.rs L149
- → method · .drop() · src/nvidia.rs L192

### .drop() · [src/nvidia.rs:192](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L192)

`src_nvidia_driver_drop` · группа 4

- ← method · Driver · src/nvidia.rs L190

### Session · [src/nvidia.rs:200](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L200)

`src_nvidia_session` · группа 4

- ← references · session() · src/nvidia.rs L224
- → references · Handle · src/nvidia.rs L147
- → references · SessionFn · src/nvidia.rs L151
- → method · .drop() · src/nvidia.rs L202

### .drop() · [src/nvidia.rs:202](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L202)

`src_nvidia_session_drop` · группа 4

- ← method · Session · src/nvidia.rs L200

### check() · [src/nvidia.rs:210](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L210)

`src_nvidia_check` · группа 4

- ← calls · session() · src/nvidia.rs L224

### Set · [src/nvidia.rs:220](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L220)

`src_nvidia_set` · группа 4


### Delete · [src/nvidia.rs:221](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L221)

`src_nvidia_delete` · группа 4


### Version · [src/nvidia.rs:222](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L222)

`src_nvidia_version` · группа 4


### Write · [src/nvidia.rs:223](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L223)

`src_nvidia_write` · группа 4

- ← references · session() · src/nvidia.rs L224

### session() · [src/nvidia.rs:224](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L224)

`src_nvidia_session_fcbdc4` · группа 4

- ← calls · scan() · src/nvidia.rs L126
- → calls · system_program() · src/host.rs L10
- → calls · LoadLibraryExW() · src/nvidia.rs L157
- → calls · GetProcAddress() · src/nvidia.rs L158
- → calls · check() · src/nvidia.rs L210
- → calls · profile() · src/nvidia/plan.rs L29
- → references · Library · src/nvidia.rs L180
- → references · Driver · src/nvidia.rs L190
- → references · Session · src/nvidia.rs L200
- → references · T · внешний символ
- → references · NvidiaAudit · src/nvidia.rs L16
- → references · Write · src/nvidia.rs L223
- → ?calls · .load() · src/nvidia/plan.rs L135
- → ?calls · .delete() · src/registry.rs L196
- → ?calls · .save() · src/nvidia/plan.rs L147

### selected_reference_matches_the_shipped_nip() · [src/nvidia.rs:351](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L351)

`src_nvidia_selected_reference_matches_the_shipped_nip` · группа 4


### desktop_reference_matches_only_selected_dwords() · [src/nvidia.rs:370](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L370)

`src_nvidia_desktop_reference_matches_only_selected_dwords` · группа 4

- → calls · inspect() · src/nvidia.rs L62

### missing_drs_settings_are_never_counted_as_zeroes() · [src/nvidia.rs:379](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/nvidia.rs#L379)

`src_nvidia_missing_drs_settings_are_never_counted_as_zeroes` · группа 4

- → calls · inspect() · src/nvidia.rs L62
