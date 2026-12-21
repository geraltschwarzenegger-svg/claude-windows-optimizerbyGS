# src/health.rs

Проверка резервного хранилища и медиасеансов. Неизвестный ответ DISM не означает выключенное состояние.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/host.rs (3)

**Входящие явные связи** · src/inspector.rs (1)

**Требуют проверки** · src/inspector.rs (1)

## Действия

- Обслуживание · Резерв Windows и медиасеансы — Studio

## Пройденные тесты этого файла

- ‘health::tests::dism_reserve_is_independent_of_servicing_activity’
- ‘health::tests::unknown_and_conflicting_reserve_output_do_not_imply_disabled’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### health.rs · [src/health.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L1)

`src_health` · группа 16


### Health · [src/health.rs:6](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L6)

`src_health_health` · группа 16

- ← references · scan() · src/health.rs L21
- → references · Service · src/health.rs L14
- ← ?references · FullPcSnapshot · src/inspector.rs L220

### Service · [src/health.rs:14](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L14)

`src_health_service` · группа 16

- ← references · Health · src/health.rs L6
- ← references · services() · src/health.rs L173

### scan() · [src/health.rs:21](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L21)

`src_health_scan` · группа 16

- → references · Health · src/health.rs L6
- → calls · media_count() · src/health.rs L130
- → calls · reserve() · src/health.rs L80
- → calls · services() · src/health.rs L173
- ← calls · collect_snapshot_with_store() · src/inspector.rs L694

### parse_reserve() · [src/health.rs:31](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L31)

`src_health_parse_reserve` · группа 16

- ← calls · read_reserve() · src/health.rs L96
- ← ?calls · dism_reserve_is_independent_of_servicing_activity() · src/health.rs L223
- ← ?calls · unknown_and_conflicting_reserve_output_do_not_imply_disabled() · src/health.rs L233

### Reserve · [src/health.rs:77](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L77)

`src_health_reserve` · группа 16

- ← references · CACHE · src/health.rs L78
- ← references · read_reserve() · src/health.rs L96
- ← references · reserve() · src/health.rs L80

### CACHE · [src/health.rs:78](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L78)

`src_health_cache` · группа 16

- → references · Mutex · внешний символ
- → references · Reserve · src/health.rs L77

### reserve() · [src/health.rs:80](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L80)

`src_health_reserve_5bac43` · группа 16

- → calls · is_admin() · src/host.rs L79
- → calls · read_reserve() · src/health.rs L96
- ← calls · scan() · src/health.rs L21
- → references · Reserve · src/health.rs L77

### read_reserve() · [src/health.rs:96](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L96)

`src_health_read_reserve` · группа 16

- → calls · system_program() · src/host.rs L10
- → calls · parse_reserve() · src/health.rs L31
- → calls · output_text() · src/host.rs L217
- ← calls · reserve() · src/health.rs L80
- → references · Reserve · src/health.rs L77

### media_count() · [src/health.rs:130](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L130)

`src_health_media_count` · группа 16

- ← calls · scan() · src/health.rs L21

### Handle · [src/health.rs:150](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L150)

`src_health_handle` · группа 16

- ← references · running() · src/health.rs L158
- → references · SC_HANDLE · внешний символ
- → method · .drop() · src/health.rs L152

### .drop() · [src/health.rs:152](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L152)

`src_health_handle_drop` · группа 16

- ← method · Handle · src/health.rs L150

### running() · [src/health.rs:158](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L158)

`src_health_running` · группа 16

- → references · Handle · src/health.rs L150
- ← calls · services() · src/health.rs L173

### services() · [src/health.rs:173](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L173)

`src_health_services` · группа 16

- ← calls · scan() · src/health.rs L21
- → calls · running() · src/health.rs L158
- → references · Service · src/health.rs L14

### dism_reserve_is_independent_of_servicing_activity() · [src/health.rs:223](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L223)

`src_health_dism_reserve_is_independent_of_servicing_activity` · группа 16

- → ?calls · parse_reserve() · src/health.rs L31

### unknown_and_conflicting_reserve_output_do_not_imply_disabled() · [src/health.rs:233](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/health.rs#L233)

`src_health_unknown_and_conflicting_reserve_output_do_not_imply_disabled` · группа 16

- → ?calls · parse_reserve() · src/health.rs L31
