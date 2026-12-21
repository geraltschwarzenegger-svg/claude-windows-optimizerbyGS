# src/startup.rs

Сравнение Run по представлениям реестра, явное запоминание списка.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Входящие явные связи** · src/gui.rs (2), src/diagnostics.rs (1)

**Требуют проверки** · src/gui.rs (3), src/diagnostics.rs (1)

## Действия

- Главная · Новое в автозагрузке · «Показать», «Оставить» — Частично
- Обслуживание · Что запускается вместе с Windows · «Показать / Обновить» — Частично

## Пройденные тесты этого файла

- ‘startup::tests::incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite’
- ‘startup::tests::snapshot_is_explicit_and_contains_no_command’
- ‘startup::tests::views_are_distinct_and_change_requires_new_acknowledgement’
- ‘startup::tests::windows_run_inventory_scan_never_creates_a_directory’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### startup.rs · [src/startup.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L1)

`src_startup` · группа 18


### BASELINE · [src/startup.rs:12](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L12)

`src_startup_baseline` · группа 18


### MAX_BYTES · [src/startup.rs:13](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L13)

`src_startup_max_bytes` · группа 18


### StartupReport · [src/startup.rs:16](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L16)

`src_startup_startupreport` · группа 18

- → references · Snapshot · src/startup.rs L31
- ← references · accept() · src/startup.rs L147
- ← references · save_checked() · src/startup.rs L151
- ← references · compare() · src/startup.rs L100
- ← references · scan() · src/startup.rs L141
- ← ?references · ExovanceGuiApp · src/gui.rs L266
- ← ?references · WorkerCommand · src/gui.rs L145
- ← ?references · WorkerEvent · src/gui.rs L247
- ← ?references · startup_counts() · src/diagnostics.rs L126

### Snapshot · [src/startup.rs:31](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L31)

`src_startup_snapshot` · группа 18

- ← references · enumerate() · src/startup.rs L177
- ← references · StartupReport · src/startup.rs L16
- ← references · read_baseline() · src/startup.rs L87
- → references · Entry · src/startup.rs L36
- ← references · compare() · src/startup.rs L100
- ← references · sample() · src/startup.rs L316
- → method · .insert() · src/startup.rs L50

### Entry · [src/startup.rs:36](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L36)

`src_startup_entry` · группа 18

- ← references · Snapshot · src/startup.rs L31

### fingerprint() · [src/startup.rs:43](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L43)

`src_startup_fingerprint` · группа 18

- ← calls · .insert() · src/startup.rs L50

### .insert() · [src/startup.rs:50](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L50)

`src_startup_snapshot_insert` · группа 18

- ← calls · sample() · src/startup.rs L316
- → calls · fingerprint() · src/startup.rs L43
- ← calls · snapshot_is_explicit_and_contains_no_command() · src/startup.rs L336
- ← calls · views_are_distinct_and_change_requires_new_acknowledgement() · src/startup.rs L361
- ← method · Snapshot · src/startup.rs L31

### read_baseline() · [src/startup.rs:87](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L87)

`src_startup_read_baseline` · группа 18

- ← calls · compare() · src/startup.rs L100
- → references · Snapshot · src/startup.rs L31
- ← ?calls · incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite() · src/startup.rs L385
- ← ?calls · views_are_distinct_and_change_requires_new_acknowledgement() · src/startup.rs L361

### compare() · [src/startup.rs:100](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L100)

`src_startup_compare` · группа 18

- → calls · read_baseline() · src/startup.rs L87
- ← calls · incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite() · src/startup.rs L385
- ← calls · scan() · src/startup.rs L141
- ← calls · snapshot_is_explicit_and_contains_no_command() · src/startup.rs L336
- ← calls · views_are_distinct_and_change_requires_new_acknowledgement() · src/startup.rs L361
- → references · Snapshot · src/startup.rs L31
- → references · StartupReport · src/startup.rs L16

### scan() · [src/startup.rs:141](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L141)

`src_startup_scan` · группа 18

- ← calls · collect() · src/diagnostics.rs L103
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · accept() · src/startup.rs L147
- → calls · compare() · src/startup.rs L100
- ← calls · windows_run_inventory_scan_never_creates_a_directory() · src/startup.rs L327
- → references · StartupReport · src/startup.rs L16

### accept() · [src/startup.rs:147](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L147)

`src_startup_accept` · группа 18

- ← calls · worker_loop() · src/gui.rs L988
- → calls · save_checked() · src/startup.rs L151
- → calls · scan() · src/startup.rs L141
- → references · StartupReport · src/startup.rs L16

### save_checked() · [src/startup.rs:151](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L151)

`src_startup_save_checked` · группа 18

- ← calls · accept() · src/startup.rs L147
- ← calls · incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite() · src/startup.rs L385
- ← calls · snapshot_is_explicit_and_contains_no_command() · src/startup.rs L336
- ← calls · views_are_distinct_and_change_requires_new_acknowledgement() · src/startup.rs L361
- → references · StartupReport · src/startup.rs L16

### enumerate() · [src/startup.rs:177](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L177)

`src_startup_enumerate` · группа 18

- → references · Snapshot · src/startup.rs L31

### root() · [src/startup.rs:312](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L312)

`src_startup_root` · группа 18

- ← calls · incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite() · src/startup.rs L385
- ← calls · snapshot_is_explicit_and_contains_no_command() · src/startup.rs L336
- ← calls · views_are_distinct_and_change_requires_new_acknowledgement() · src/startup.rs L361
- ← calls · windows_run_inventory_scan_never_creates_a_directory() · src/startup.rs L327

### sample() · [src/startup.rs:316](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L316)

`src_startup_sample` · группа 18

- ← calls · incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite() · src/startup.rs L385
- → calls · .insert() · src/startup.rs L50
- ← calls · snapshot_is_explicit_and_contains_no_command() · src/startup.rs L336
- ← calls · views_are_distinct_and_change_requires_new_acknowledgement() · src/startup.rs L361
- → references · Snapshot · src/startup.rs L31

### windows_run_inventory_scan_never_creates_a_directory() · [src/startup.rs:327](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L327)

`src_startup_windows_run_inventory_scan_never_creates_a_directory` · группа 18

- → calls · root() · src/startup.rs L312
- → calls · scan() · src/startup.rs L141

### snapshot_is_explicit_and_contains_no_command() · [src/startup.rs:336](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L336)

`src_startup_snapshot_is_explicit_and_contains_no_command` · группа 18

- → calls · root() · src/startup.rs L312
- → calls · sample() · src/startup.rs L316
- → calls · .insert() · src/startup.rs L50
- → calls · compare() · src/startup.rs L100
- → calls · save_checked() · src/startup.rs L151

### views_are_distinct_and_change_requires_new_acknowledgement() · [src/startup.rs:361](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L361)

`src_startup_views_are_distinct_and_change_requires_new_acknowledgement` · группа 18

- → calls · root() · src/startup.rs L312
- → calls · compare() · src/startup.rs L100
- → calls · sample() · src/startup.rs L316
- → calls · save_checked() · src/startup.rs L151
- → calls · .insert() · src/startup.rs L50
- → ?calls · read_baseline() · src/startup.rs L87

### incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite() · [src/startup.rs:385](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/startup.rs#L385)

`src_startup_incomplete_scans_and_broken_baselines_do_not_show_removals_or_overwrite` · группа 18

- → calls · root() · src/startup.rs L312
- → calls · compare() · src/startup.rs L100
- → calls · sample() · src/startup.rs L316
- → calls · save_checked() · src/startup.rs L151
- → ?calls · read_baseline() · src/startup.rs L87
