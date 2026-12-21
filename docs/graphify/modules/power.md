# src/power.rs

PowerCfg, известные GUID, проверки источников, экспорт, смена активной схемы и восстановление.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/journal.rs (9), src/host.rs (4), src/model.rs (1), src/registry.rs (1), src/power_manager.rs (1), src/bundle.rs (1), src/ui.rs (1)

**Входящие явные связи** · src/gui.rs (5), src/diagnostics.rs (4), src/inspector.rs (1), src/main.rs (1)

## Действия

- Железо · LLC Balanced / Ultimate — Studio
- Железо · Вернуть предыдущую схему — Studio

## Пройденные тесты этого файла

- ‘power::tests::arsenza_import_uses_its_own_guid_and_keeps_attribution’
- ‘power::tests::existing_scheme_updates_description_without_reimporting_settings’
- ‘power::tests::failed_backup_never_reaches_import_or_activation’
- ‘power::tests::llc_balanced_backs_up_configures_and_reuses_the_scheme’
- ‘power::tests::llc_files_use_separate_guids_and_preserve_installed_schemes’
- ‘power::tests::localized_schemes_and_nested_parentheses_are_preserved’
- ‘power::tests::path_with_spaces_and_shell_metacharacters_is_a_single_argument’
- ‘power::tests::reversed_parentheses_in_powercfg_output_do_not_panic’
- ‘power::tests::v5_balanced_ultimate_recover_and_preserve_existing_plans’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### power.rs · [src/power.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L1)

`src_power` · группа 6


### Profile · [src/power.rs:16](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L16)

`src_power_profile` · группа 6

- ← references · ARSENZA · src/power.rs L30
- ← references · EXOVANCE · src/power.rs L23
- ← references · IMPORT_BALANCED · src/power.rs L39
- ← references · IMPORT_ULTIMATE · src/power.rs L46
- → references · Uuid · внешний символ
- ← references · StagedPower · src/power.rs L841
- ← references · activate() · src/power.rs L416
- ← references · activation_plan() · src/power.rs L154

### EXOVANCE · [src/power.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L23)

`src_power_exovance` · группа 6

- → references · Profile · src/power.rs L16

### ARSENZA · [src/power.rs:30](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L30)

`src_power_arsenza` · группа 6

- → references · Profile · src/power.rs L16

### IMPORT_BALANCED · [src/power.rs:39](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L39)

`src_power_import_balanced` · группа 6

- → references · Profile · src/power.rs L16

### IMPORT_ULTIMATE · [src/power.rs:46](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L46)

`src_power_import_ultimate` · группа 6

- → references · Profile · src/power.rs L16

### WINDOWS_BALANCED · [src/power.rs:52](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L52)

`src_power_windows_balanced` · группа 6


### LLC_BALANCED_ID · [src/power.rs:53](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L53)

`src_power_llc_balanced_id` · группа 6

- → references · Uuid · внешний символ

### LLC_BALANCED_NAME · [src/power.rs:54](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L54)

`src_power_llc_balanced_name` · группа 6


### LLC_BALANCED_AC_SETTINGS · [src/power.rs:55](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L55)

`src_power_llc_balanced_ac_settings` · группа 6


### Scheme · [src/power.rs:64](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L64)

`src_power_scheme` · группа 6

- → references · Uuid · внешний символ
- ← references · list() · src/power.rs L142
- ← references · parse_schemes() · src/power.rs L70

### parse_schemes() · [src/power.rs:70](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L70)

`src_power_parse_schemes` · группа 6

- ← calls · list() · src/power.rs L142
- ← calls · localized_schemes_and_nested_parentheses_are_preserved() · src/power.rs L670
- → calls · clean() · src/model.rs L73
- ← calls · .active_scheme() · src/power.rs L99
- ← calls · reversed_parentheses_in_powercfg_output_do_not_panic() · src/power.rs L678
- → references · Scheme · src/power.rs L64

### PowerCommand · [src/power.rs:96](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L96)

`src_power_powercommand` · группа 6

- ← references · collect() · src/diagnostics.rs L103
- ← references · collect_with_store() · src/diagnostics.rs L200
- ← references · activate() · src/power.rs L416
- ← references · activate_llc_balanced() · src/power.rs L263
- ← references · active() · src/power.rs L150
- ← references · backup_active_scheme() · src/power.rs L174
- ← references · checked_change() · src/power.rs L340
- ← references · list() · src/power.rs L142
- ← references · recover() · src/power.rs L321
- ← references · run_logged_power_command() · src/power.rs L228
- ← references · switch_back() · src/power.rs L389
- ← references · verify_activation() · src/power.rs L242
- ← implements · FakePower · src/diagnostics.rs L329
- ← implements · StagedPower · src/power.rs L841
- ← implements · WindowsPower · src/power.rs L107
- → method · .command() · src/power.rs L97
- → method · .active_scheme() · src/power.rs L99

### .command() · [src/power.rs:97](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L97)

`src_power_powercommand_command` · группа 6

- ← method · PowerCommand · src/power.rs L96

### .active_scheme() · [src/power.rs:99](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L99)

`src_power_powercommand_active_scheme` · группа 6

- → calls · args() · src/power.rs L138
- → calls · parse_schemes() · src/power.rs L70
- → calls · .command() · src/power.rs L852
- → references · Uuid · внешний символ
- ← method · PowerCommand · src/power.rs L96

### WindowsPower · [src/power.rs:107](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L107)

`src_power_windowspower` · группа 6

- → implements · PowerCommand · src/power.rs L96
- → method · .command() · src/power.rs L109
- → method · .active_scheme() · src/power.rs L114

### .command() · [src/power.rs:109](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L109)

`src_power_windowspower_command` · группа 6

- → calls · run() · src/host.rs L220
- ← method · WindowsPower · src/power.rs L107

### .active_scheme() · [src/power.rs:114](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L114)

`src_power_windowspower_active_scheme` · группа 6

- → references · Uuid · внешний символ
- ← method · WindowsPower · src/power.rs L107

### args() · [src/power.rs:138](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L138)

`src_power_args` · группа 6

- ← calls · activate_llc_balanced() · src/power.rs L263
- ← calls · list() · src/power.rs L142
- ← calls · .active_scheme() · src/power.rs L99
- ← calls · recover() · src/power.rs L321
- ← ?calls · llc_balanced_backs_up_configures_and_reuses_the_scheme() · src/power.rs L727
- ← ?calls · switch_back() · src/power.rs L389

### list() · [src/power.rs:142](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L142)

`src_power_list` · группа 6

- → calls · args() · src/power.rs L138
- → calls · parse_schemes() · src/power.rs L70
- → calls · .command() · src/power.rs L852
- → references · Scheme · src/power.rs L64
- → references · PowerCommand · src/power.rs L96

### active() · [src/power.rs:150](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L150)

`src_power_active` · группа 6

- ← calls · collect_with_store() · src/diagnostics.rs L200
- ← calls · worker_loop() · src/gui.rs L988
- ← calls · activate() · src/power.rs L416
- ← calls · activate_llc_balanced() · src/power.rs L263
- → calls · .active_scheme() · src/power.rs L849
- ← calls · checked_change() · src/power.rs L340
- ← calls · recover() · src/power.rs L321
- ← calls · run_power_menu() · src/power.rs L462
- ← calls · switch_back() · src/power.rs L389
- ← calls · verify_activation() · src/power.rs L242
- → references · Uuid · внешний символ
- → references · PowerCommand · src/power.rs L96

### activation_plan() · [src/power.rs:154](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L154)

`src_power_activation_plan` · группа 6

- ← calls · activate() · src/power.rs L416
- ← calls · arsenza_import_uses_its_own_guid_and_keeps_attribution() · src/power.rs L707
- ← calls · existing_scheme_updates_description_without_reimporting_settings() · src/power.rs L685
- ← calls · llc_files_use_separate_guids_and_preserve_installed_schemes() · src/power.rs L651
- ← calls · path_with_spaces_and_shell_metacharacters_is_a_single_argument() · src/power.rs L693
- → references · Profile · src/power.rs L16

### backup_active_scheme() · [src/power.rs:174](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L174)

`src_power_backup_active_scheme` · группа 6

- ← calls · activate_llc_balanced() · src/power.rs L263
- → calls · .command() · src/power.rs L852
- ← calls · checked_change() · src/power.rs L340
- → references · Journal · src/journal.rs L9
- → references · PowerCommand · src/power.rs L96
- → references · Uuid · внешний символ

### read_hiberboot_status() · [src/power.rs:200](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L200)

`src_power_read_hiberboot_status` · группа 6

- ← calls · collect_power_state() · src/inspector.rs L480
- ← calls · check_hiberboot_and_log() · src/power.rs L208
- ← calls · run_power_menu() · src/power.rs L462
- → references · RegStore · src/registry.rs L206

### check_hiberboot_and_log() · [src/power.rs:208](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L208)

`src_power_check_hiberboot_and_log` · группа 6

- → calls · read_hiberboot_status() · src/power.rs L200
- ← calls · verify_activation() · src/power.rs L242
- → references · Journal · src/journal.rs L9

### run_logged_power_command() · [src/power.rs:228](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L228)

`src_power_run_logged_power_command` · группа 6

- ← calls · activate_llc_balanced() · src/power.rs L263
- ← calls · checked_change() · src/power.rs L340
- → calls · .command() · src/power.rs L852
- → references · Journal · src/journal.rs L9
- → references · PowerCommand · src/power.rs L96

### verify_activation() · [src/power.rs:242](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L242)

`src_power_verify_activation` · группа 6

- ← calls · activate_llc_balanced() · src/power.rs L263
- ← calls · checked_change() · src/power.rs L340
- → calls · active() · src/power.rs L150
- → calls · check_hiberboot_and_log() · src/power.rs L208
- → references · Journal · src/journal.rs L9
- → references · PowerCommand · src/power.rs L96
- → references · Uuid · внешний символ

### activate_llc_balanced() · [src/power.rs:263](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L263)

`src_power_activate_llc_balanced` · группа 6

- ← calls · worker_loop() · src/gui.rs L988
- → calls · active() · src/power.rs L150
- → calls · backup_active_scheme() · src/power.rs L174
- → calls · run_logged_power_command() · src/power.rs L228
- → calls · args() · src/power.rs L138
- → calls · .command() · src/power.rs L852
- → calls · verify_activation() · src/power.rs L242
- ← calls · llc_balanced_backs_up_configures_and_reuses_the_scheme() · src/power.rs L727
- ← calls · run_power_menu() · src/power.rs L462
- → references · Journal · src/journal.rs L9
- → references · PowerCommand · src/power.rs L96
- ← ?calls · failed_backup_never_reaches_import_or_activation() · src/power.rs L811

### recover() · [src/power.rs:321](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L321)

`src_power_recover` · группа 6

- ← calls · checked_change() · src/power.rs L340
- → calls · active() · src/power.rs L150
- → calls · args() · src/power.rs L138
- → calls · .command() · src/power.rs L852
- → references · PowerCommand · src/power.rs L96
- → references · Uuid · внешний символ

### checked_change() · [src/power.rs:340](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L340)

`src_power_checked_change` · группа 6

- ← calls · activate() · src/power.rs L416
- → calls · backup_active_scheme() · src/power.rs L174
- → calls · active() · src/power.rs L150
- → calls · .command() · src/power.rs L852
- → calls · run_logged_power_command() · src/power.rs L228
- → calls · verify_activation() · src/power.rs L242
- → calls · recover() · src/power.rs L321
- ← calls · switch_back() · src/power.rs L389
- → references · Journal · src/journal.rs L9
- → references · PowerCommand · src/power.rs L96
- → references · Uuid · внешний символ

### switch_back() · [src/power.rs:389](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L389)

`src_power_switch_back` · группа 6

- ← calls · worker_loop() · src/gui.rs L988
- → calls · active() · src/power.rs L150
- → calls · checked_change() · src/power.rs L340
- ← calls · v5_balanced_ultimate_recover_and_preserve_existing_plans() · src/power.rs L879
- → references · Journal · src/journal.rs L9
- → references · PowerCommand · src/power.rs L96
- → references · Uuid · внешний символ
- → ?calls · args() · src/power.rs L138

### activate() · [src/power.rs:416](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L416)

`src_power_activate` · группа 6

- ← calls · worker_loop() · src/gui.rs L988
- → calls · active() · src/power.rs L150
- → calls · activation_plan() · src/power.rs L154
- → calls · checked_change() · src/power.rs L340
- ← calls · run_power_menu() · src/power.rs L462
- ← calls · v5_balanced_ultimate_recover_and_preserve_existing_plans() · src/power.rs L879
- → references · Journal · src/journal.rs L9
- → references · PowerCommand · src/power.rs L96
- → references · Profile · src/power.rs L16
- ← ?calls · failed_backup_never_reaches_import_or_activation() · src/power.rs L811

### source_file() · [src/power.rs:457](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L457)

`src_power_source_file` · группа 6

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · llc_files_use_separate_guids_and_preserve_installed_schemes() · src/power.rs L651
- ← calls · run_power_menu() · src/power.rs L462
- → calls · resolve_resource() · src/host.rs L252
- ← calls · v5_balanced_ultimate_recover_and_preserve_existing_plans() · src/power.rs L879

### run_power_menu() · [src/power.rs:462](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L462)

`src_power_run_power_menu` · группа 6

- ← calls · run() · src/main.rs L182
- → calls · source_file() · src/power.rs L457
- → calls · activate() · src/power.rs L416
- → calls · activate_llc_balanced() · src/power.rs L263
- → calls · run_power_manager_menu() · src/power_manager.rs L1442
- → calls · active() · src/power.rs L150
- → calls · read_hiberboot_status() · src/power.rs L200
- → calls · run() · src/host.rs L220
- → calls · system_program() · src/host.rs L10
- → references · Bundle · src/bundle.rs L23
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244

### llc_files_use_separate_guids_and_preserve_installed_schemes() · [src/power.rs:651](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L651)

`src_power_llc_files_use_separate_guids_and_preserve_installed_schemes` · группа 6

- → calls · source_file() · src/power.rs L457
- → calls · activation_plan() · src/power.rs L154

### localized_schemes_and_nested_parentheses_are_preserved() · [src/power.rs:670](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L670)

`src_power_localized_schemes_and_nested_parentheses_are_preserved` · группа 6

- → calls · parse_schemes() · src/power.rs L70

### reversed_parentheses_in_powercfg_output_do_not_panic() · [src/power.rs:678](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L678)

`src_power_reversed_parentheses_in_powercfg_output_do_not_panic` · группа 6

- → calls · parse_schemes() · src/power.rs L70

### existing_scheme_updates_description_without_reimporting_settings() · [src/power.rs:685](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L685)

`src_power_existing_scheme_updates_description_without_reimporting_settings` · группа 6

- → calls · activation_plan() · src/power.rs L154

### path_with_spaces_and_shell_metacharacters_is_a_single_argument() · [src/power.rs:693](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L693)

`src_power_path_with_spaces_and_shell_metacharacters_is_a_single_argument` · группа 6

- → calls · activation_plan() · src/power.rs L154

### arsenza_import_uses_its_own_guid_and_keeps_attribution() · [src/power.rs:707](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L707)

`src_power_arsenza_import_uses_its_own_guid_and_keeps_attribution` · группа 6

- → calls · activation_plan() · src/power.rs L154

### llc_balanced_backs_up_configures_and_reuses_the_scheme() · [src/power.rs:727](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L727)

`src_power_llc_balanced_backs_up_configures_and_reuses_the_scheme` · группа 6

- → calls · activate_llc_balanced() · src/power.rs L263
- → ?calls · args() · src/power.rs L138

### failed_backup_never_reaches_import_or_activation() · [src/power.rs:811](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L811)

`src_power_failed_backup_never_reaches_import_or_activation` · группа 6

- → ?calls · activate() · src/power.rs L416
- → ?calls · activate_llc_balanced() · src/power.rs L263

### StagedPower · [src/power.rs:841](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L841)

`src_power_stagedpower` · группа 6

- → references · Profile · src/power.rs L16
- → references · Uuid · внешний символ
- → implements · PowerCommand · src/power.rs L96
- → method · .active_scheme() · src/power.rs L849
- → method · .command() · src/power.rs L852

### .active_scheme() · [src/power.rs:849](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L849)

`src_power_stagedpower_active_scheme` · группа 6

- ← calls · active() · src/power.rs L150
- → references · Uuid · внешний символ
- ← method · StagedPower · src/power.rs L841

### .command() · [src/power.rs:852](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L852)

`src_power_stagedpower_command` · группа 6

- ← calls · activate_llc_balanced() · src/power.rs L263
- ← calls · backup_active_scheme() · src/power.rs L174
- ← calls · checked_change() · src/power.rs L340
- ← calls · list() · src/power.rs L142
- ← calls · .active_scheme() · src/power.rs L99
- ← calls · recover() · src/power.rs L321
- ← calls · run_logged_power_command() · src/power.rs L228
- ← method · StagedPower · src/power.rs L841

### v5_balanced_ultimate_recover_and_preserve_existing_plans() · [src/power.rs:879](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power.rs#L879)

`src_power_v5_balanced_ultimate_recover_and_preserve_existing_plans` · группа 6

- → calls · source_file() · src/power.rs L457
- → calls · activate() · src/power.rs L416
- → calls · switch_back() · src/power.rs L389
