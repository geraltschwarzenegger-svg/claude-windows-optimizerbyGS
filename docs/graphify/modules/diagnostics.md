# src/diagnostics.rs

Сбор полей JSON, ошибки чтения и сохранение в новый файл. Отчёт не включать в публичный пакет.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/registry.rs (5), src/power.rs (4), src/profile.rs (3), src/inspector.rs (2), src/bundle.rs (2), src/gpu.rs (2), src/host.rs (1), src/startup.rs (1), src/network.rs (1)

**Входящие явные связи** · src/gui.rs (2), src/main.rs (2)

**Требуют проверки** · src/inspector.rs (1), src/registry.rs (1), src/startup.rs (1)

## Действия

- Главная · Отчёт JSON — Studio

## Пройденные тесты этого файла

- ‘diagnostics::tests::audit_counts_agree_with_overview_and_missing_data_is_not_success’
- ‘diagnostics::tests::collects_kernel_tweaks_and_gpu_targets_from_store’
- ‘diagnostics::tests::output_is_new_only_and_requires_json_extension’
- ‘diagnostics::tests::read_errors_are_reported_and_never_trigger_writes’
- ‘diagnostics::tests::reads_only_the_two_allowed_power_commands’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### diagnostics.rs · [src/diagnostics.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L1)

`src_diagnostics` · группа 2


### read_dword_opt() · [src/diagnostics.rs:18](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L18)

`src_diagnostics_read_dword_opt` · группа 2

- → references · RegStore · src/registry.rs L206

### collect_kernel_tweaks() · [src/diagnostics.rs:25](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L25)

`src_diagnostics_collect_kernel_tweaks` · группа 2

- → references · RegStore · src/registry.rs L206
- → references · Value · внешний символ

### collect_gpu_targets() · [src/diagnostics.rs:75](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L75)

`src_diagnostics_collect_gpu_targets` · группа 33

- → calls · discover_gpu_targets() · src/gpu.rs L428
- → calls · inspect_gpu_adapter() · src/gpu.rs L857
- → references · Value · внешний символ
- → references · RegStore · src/registry.rs L206

### collect() · [src/diagnostics.rs:103](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L103)

`src_diagnostics_collect` · группа 2

- → calls · collect_with_store() · src/diagnostics.rs L200
- → calls · collect_live_snapshot() · src/inspector.rs L565
- → calls · add_audit() · src/diagnostics.rs L154
- → calls · data_root() · src/host.rs L39
- → calls · scan() · src/startup.rs L141
- → calls · startup_counts() · src/diagnostics.rs L126
- → calls · load_profile() · src/profile.rs L148
- → calls · evaluate_drift() · src/profile.rs L373
- → calls · profile_path() · src/profile.rs L144
- ← calls · read_errors_are_reported_and_never_trigger_writes() · src/diagnostics.rs L376
- ← calls · reads_only_the_two_allowed_power_commands() · src/diagnostics.rs L350
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · run() · src/main.rs L182
- → references · Bundle · src/bundle.rs L23
- → references · PowerCommand · src/power.rs L96
- → references · Value · внешний символ

### startup_counts() · [src/diagnostics.rs:126](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L126)

`src_diagnostics_startup_counts` · группа 2

- ← calls · audit_counts_agree_with_overview_and_missing_data_is_not_success() · src/diagnostics.rs L472
- ← calls · collect() · src/diagnostics.rs L103
- → references · Value · внешний символ
- → ?references · StartupReport · src/startup.rs L16

### module_audit() · [src/diagnostics.rs:133](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L133)

`src_diagnostics_module_audit` · группа 2

- ← calls · add_audit() · src/diagnostics.rs L154
- → calls · summarize_audit() · src/registry.rs L129
- → references · Value · внешний символ
- → ?references · RegEntryAudit · src/registry.rs L65

### add_audit() · [src/diagnostics.rs:154](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L154)

`src_diagnostics_add_audit` · группа 2

- → calls · module_audit() · src/diagnostics.rs L133
- ← calls · audit_counts_agree_with_overview_and_missing_data_is_not_success() · src/diagnostics.rs L472
- ← calls · collect() · src/diagnostics.rs L103
- → references · Value · внешний символ
- → ?references · FullPcSnapshot · src/inspector.rs L220

### collect_with_store() · [src/diagnostics.rs:200](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L200)

`src_diagnostics_collect_with_store` · группа 2

- ← calls · collect() · src/diagnostics.rs L103
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · active() · src/power.rs L150
- ← calls · collects_kernel_tweaks_and_gpu_targets_from_store() · src/diagnostics.rs L388
- → references · Bundle · src/bundle.rs L23
- → references · PowerCommand · src/power.rs L96
- → references · RegStore · src/registry.rs L206
- → references · Value · внешний символ

### save_new() · [src/diagnostics.rs:296](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L296)

`src_diagnostics_save_new` · группа 2

- ← calls · output_is_new_only_and_requires_json_extension() · src/diagnostics.rs L499
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · run() · src/main.rs L182

### GUID · [src/diagnostics.rs:327](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L327)

`src_diagnostics_guid` · группа 2


### FakePower · [src/diagnostics.rs:329](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L329)

`src_diagnostics_fakepower` · группа 6

- → implements · PowerCommand · src/power.rs L96
- → method · .command() · src/diagnostics.rs L335

### .command() · [src/diagnostics.rs:335](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L335)

`src_diagnostics_fakepower_command` · группа 6

- ← method · FakePower · src/diagnostics.rs L329

### reads_only_the_two_allowed_power_commands() · [src/diagnostics.rs:350](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L350)

`src_diagnostics_reads_only_the_two_allowed_power_commands` · группа 2

- → calls · collect() · src/diagnostics.rs L103

### read_errors_are_reported_and_never_trigger_writes() · [src/diagnostics.rs:376](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L376)

`src_diagnostics_read_errors_are_reported_and_never_trigger_writes` · группа 2

- → calls · collect() · src/diagnostics.rs L103

### collects_kernel_tweaks_and_gpu_targets_from_store() · [src/diagnostics.rs:388](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L388)

`src_diagnostics_collects_kernel_tweaks_and_gpu_targets_from_store` · группа 2

- → calls · collect_with_store() · src/diagnostics.rs L200

### audit_counts_agree_with_overview_and_missing_data_is_not_success() · [src/diagnostics.rs:472](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L472)

`src_diagnostics_audit_counts_agree_with_overview_and_missing_data_is_not_success` · группа 2

- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · add_audit() · src/diagnostics.rs L154
- → calls · startup_counts() · src/diagnostics.rs L126

### output_is_new_only_and_requires_json_extension() · [src/diagnostics.rs:499](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/diagnostics.rs#L499)

`src_diagnostics_output_is_new_only_and_requires_json_extension` · группа 2

- → calls · save_new() · src/diagnostics.rs L296
