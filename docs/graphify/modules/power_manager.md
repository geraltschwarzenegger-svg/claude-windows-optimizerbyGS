# src/power_manager.rs

Дерево AC и DC, сравнение, резервирование, аудит, видимость параметров и управление схемами.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/host.rs (7), src/journal.rs (6), src/registry.rs (6), src/ui.rs (4), src/model.rs (2)

**Входящие явные связи** · src/gui.rs (14), src/inspector.rs (5), src/power.rs (1)

**Требуют проверки** · src/registry.rs (2)

## Действия

- Железо · Сравнение и редактор AC/DC — Studio

## Пройденные тесты этого файла

- ‘power_manager::tests::audit_catches_15min_display_off_and_fixes_both_ac_and_dc’
- ‘power_manager::tests::compare_schemes_diff_highlights_differences’
- ‘power_manager::tests::embedded_exovance_v2_pow_imports_and_matches_baseline_when_elevated’
- ‘power_manager::tests::idle_policy_rejects_stale_schemes_and_unreadable_values’
- ‘power_manager::tests::incomplete_power_baseline_never_reports_success_or_creates_missing_settings’
- ‘power_manager::tests::rust_power_scheme_manager_tree_visibility_and_safety_work’
- ‘power_manager::tests::unhide_creates_reversible_backup_snapshot’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### power_manager.rs · [src/power_manager.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1)

`src_power_manager` · группа 5


### SUB_NO_SUBGROUP · [src/power_manager.rs:13](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L13)

`src_power_manager_sub_no_subgroup` · группа 5

- → references · Uuid · внешний символ

### SUB_DISK · [src/power_manager.rs:14](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L14)

`src_power_manager_sub_disk` · группа 5

- → references · Uuid · внешний символ

### SUB_SLEEP · [src/power_manager.rs:15](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L15)

`src_power_manager_sub_sleep` · группа 5

- → references · Uuid · внешний символ

### SUB_USB · [src/power_manager.rs:16](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L16)

`src_power_manager_sub_usb` · группа 5

- → references · Uuid · внешний символ

### SUB_INTSTEER · [src/power_manager.rs:17](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L17)

`src_power_manager_sub_intsteer` · группа 5

- → references · Uuid · внешний символ

### SUB_PROCESSOR · [src/power_manager.rs:18](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L18)

`src_power_manager_sub_processor` · группа 5

- → references · Uuid · внешний символ

### SUB_VIDEO · [src/power_manager.rs:19](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L19)

`src_power_manager_sub_video` · группа 5

- → references · Uuid · внешний символ

### SET_DISPLAY_OFF · [src/power_manager.rs:21](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L21)

`src_power_manager_set_display_off` · группа 5

- → references · Uuid · внешний символ

### SET_CONSOLE_LOCK_OFF · [src/power_manager.rs:22](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L22)

`src_power_manager_set_console_lock_off` · группа 5

- → references · Uuid · внешний символ

### SET_DISPLAY_DIM · [src/power_manager.rs:23](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L23)

`src_power_manager_set_display_dim` · группа 5

- → references · Uuid · внешний символ

### SET_ADAPTIVE_DISPLAY · [src/power_manager.rs:24](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L24)

`src_power_manager_set_adaptive_display` · группа 5

- → references · Uuid · внешний символ

### SET_SLEEP_AFTER · [src/power_manager.rs:25](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L25)

`src_power_manager_set_sleep_after` · группа 5

- → references · Uuid · внешний символ

### SET_HIBERNATE_AFTER · [src/power_manager.rs:26](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L26)

`src_power_manager_set_hibernate_after` · группа 5

- → references · Uuid · внешний символ

### SET_UNATTENDED_SLEEP · [src/power_manager.rs:27](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L27)

`src_power_manager_set_unattended_sleep` · группа 5

- → references · Uuid · внешний символ

### SET_HYBRID_SLEEP · [src/power_manager.rs:28](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L28)

`src_power_manager_set_hybrid_sleep` · группа 5

- → references · Uuid · внешний символ

### SET_WAKE_TIMERS · [src/power_manager.rs:29](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L29)

`src_power_manager_set_wake_timers` · группа 5

- → references · Uuid · внешний символ

### SET_USB_SEL_SUSPEND · [src/power_manager.rs:30](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L30)

`src_power_manager_set_usb_sel_suspend` · группа 5

- → references · Uuid · внешний символ

### SET_HUB_SUSPEND_TIMEOUT · [src/power_manager.rs:31](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L31)

`src_power_manager_set_hub_suspend_timeout` · группа 5

- → references · Uuid · внешний символ

### SET_USB3_LPM · [src/power_manager.rs:32](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L32)

`src_power_manager_set_usb3_lpm` · группа 5

- → references · Uuid · внешний символ

### SET_USB_IOC_TDS · [src/power_manager.rs:33](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L33)

`src_power_manager_set_usb_ioc_tds` · группа 5

- → references · Uuid · внешний символ

### SET_AHCI_LPM · [src/power_manager.rs:34](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L34)

`src_power_manager_set_ahci_lpm` · группа 5

- → references · Uuid · внешний символ

### SET_DISK_IDLE · [src/power_manager.rs:35](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L35)

`src_power_manager_set_disk_idle` · группа 5

- → references · Uuid · внешний символ

### SET_NVME_IDLE · [src/power_manager.rs:36](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L36)

`src_power_manager_set_nvme_idle` · группа 5

- → references · Uuid · внешний символ

### SET_NVME_LATENCY · [src/power_manager.rs:37](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L37)

`src_power_manager_set_nvme_latency` · группа 5

- → references · Uuid · внешний символ

### SET_NVME_NOPPME · [src/power_manager.rs:38](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L38)

`src_power_manager_set_nvme_noppme` · группа 5

- → references · Uuid · внешний символ

### SET_MIN_CPU · [src/power_manager.rs:39](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L39)

`src_power_manager_set_min_cpu` · группа 5

- → references · Uuid · внешний символ

### SET_MAX_CPU · [src/power_manager.rs:40](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L40)

`src_power_manager_set_max_cpu` · группа 5

- → references · Uuid · внешний символ

### SET_CORE_PARK_MIN · [src/power_manager.rs:41](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L41)

`src_power_manager_set_core_park_min` · группа 5

- → references · Uuid · внешний символ

### SET_IDLE_DISABLE · [src/power_manager.rs:42](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L42)

`src_power_manager_set_idle_disable` · группа 5

- → references · Uuid · внешний символ

### SET_INTSTEER_MODE · [src/power_manager.rs:43](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L43)

`src_power_manager_set_intsteer_mode` · группа 5

- → references · Uuid · внешний символ

### SchemeSummary · [src/power_manager.rs:46](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L46)

`src_power_manager_schemesummary` · группа 13

- ← references · .list_schemes() · src/power_manager.rs L735
- → references · Uuid · внешний символ
- ← references · PowerLiveState · src/inspector.rs L198
- ← references · MockPowerBackend · src/power_manager.rs L1670
- ← references · .list_schemes() · src/power_manager.rs L1696
- ← references · .list_schemes() · src/power_manager.rs L245

### SettingKind · [src/power_manager.rs:54](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L54)

`src_power_manager_settingkind` · группа 19

- ← references · PowerSettingInfo · src/power_manager.rs L60
- ← references · render_power_value_editor() · src/gui.rs L6772
- ← references · format_setting_value() · src/power_manager.rs L484
- ← references · read_setting_kind() · src/power_manager.rs L697
- → case_of · Range · src/power_manager.rs L55
- → case_of · Options · src/power_manager.rs L56

### Range · [src/power_manager.rs:55](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L55)

`src_power_manager_settingkind_range` · группа 19

- ← case_of · SettingKind · src/power_manager.rs L54

### Options · [src/power_manager.rs:56](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L56)

`src_power_manager_settingkind_options` · группа 19

- ← references · read_setting_kind() · src/power_manager.rs L697
- ← case_of · SettingKind · src/power_manager.rs L54

### PowerSettingInfo · [src/power_manager.rs:60](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L60)

`src_power_manager_powersettinginfo` · группа 35

- → references · Uuid · внешний символ
- ← references · .list_settings() · src/power_manager.rs L787
- → references · SettingKind · src/power_manager.rs L54
- ← references · .list_settings() · src/power_manager.rs L1710
- ← references · .list_settings() · src/power_manager.rs L248
- ← references · PowerSubgroupData · src/power_manager.rs L910
- ← references · edit_single_setting() · src/power_manager.rs L1064

### BaselineExpectation · [src/power_manager.rs:72](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L72)

`src_power_manager_baselineexpectation` · группа 5

- → references · Uuid · внешний символ
- ← references · ESPORTS_BASELINE · src/power_manager.rs L83
- ← references · baseline_by_subgroup() · src/power_manager.rs L1655

### ESPORTS_BASELINE · [src/power_manager.rs:83](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L83)

`src_power_manager_esports_baseline` · группа 5

- → references · BaselineExpectation · src/power_manager.rs L72

### AuditItem · [src/power_manager.rs:231](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L231)

`src_power_manager_audititem` · группа 13

- → references · Uuid · внешний символ
- ← references · PowerLiveState · src/inspector.rs L198
- ← references · audit_scheme() · src/power_manager.rs L324
- ← references · audit_scheme_dyn() · src/power_manager.rs L328
- ← references · format_audit_report() · src/power_manager.rs L351

### PowerBackend · [src/power_manager.rs:243](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L243)

`src_power_manager_powerbackend` · группа 13

- ← implements · WinPowerBackend · src/power_manager.rs L720
- ← references · collect_power_state() · src/inspector.rs L480
- ← references · collect_snapshot_with_store() · src/inspector.rs L694
- ← references · active_scheme_label() · src/power_manager.rs L1053
- ← references · apply_esports_baseline() · src/power_manager.rs L425
- ← references · audit_scheme() · src/power_manager.rs L324
- ← references · audit_scheme_dyn() · src/power_manager.rs L328
- ← references · browse_subgroups_and_settings() · src/power_manager.rs L1162
- ← references · check_active() · src/power_manager.rs L389
- ← references · compare_schemes_diff() · src/power_manager.rs L266
- ← references · delete_scheme() · src/power_manager.rs L980
- ← references · edit_single_setting() · src/power_manager.rs L1064
- ← references · load_full_scheme_tree() · src/power_manager.rs L918
- ← references · run_quick_toggles() · src/power_manager.rs L1277
- ← references · set_idle_policy() · src/power_manager.rs L396
- ← implements · MockPowerBackend · src/power_manager.rs L1670
- → method · .active_scheme() · src/power_manager.rs L244
- → method · .list_schemes() · src/power_manager.rs L245
- → method · .set_active_scheme() · src/power_manager.rs L246
- → method · .list_subgroups() · src/power_manager.rs L247
- → method · .list_settings() · src/power_manager.rs L248
- → method · .read_value() · src/power_manager.rs L249
- → method · .write_value() · src/power_manager.rs L255

### .active_scheme() · [src/power_manager.rs:244](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L244)

`src_power_manager_powerbackend_active_scheme` · группа 13

- → references · Uuid · внешний символ
- ← method · PowerBackend · src/power_manager.rs L243

### .list_schemes() · [src/power_manager.rs:245](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L245)

`src_power_manager_powerbackend_list_schemes` · группа 13

- → references · SchemeSummary · src/power_manager.rs L46
- ← method · PowerBackend · src/power_manager.rs L243

### .set_active_scheme() · [src/power_manager.rs:246](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L246)

`src_power_manager_powerbackend_set_active_scheme` · группа 13

- → references · Uuid · внешний символ
- ← method · PowerBackend · src/power_manager.rs L243

### .list_subgroups() · [src/power_manager.rs:247](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L247)

`src_power_manager_powerbackend_list_subgroups` · группа 13

- → references · Uuid · внешний символ
- ← method · PowerBackend · src/power_manager.rs L243

### .list_settings() · [src/power_manager.rs:248](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L248)

`src_power_manager_powerbackend_list_settings` · группа 35

- → references · PowerSettingInfo · src/power_manager.rs L60
- → references · Uuid · внешний символ
- ← method · PowerBackend · src/power_manager.rs L243

### .read_value() · [src/power_manager.rs:249](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L249)

`src_power_manager_powerbackend_read_value` · группа 13

- → references · Uuid · внешний символ
- ← method · PowerBackend · src/power_manager.rs L243

### .write_value() · [src/power_manager.rs:255](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L255)

`src_power_manager_powerbackend_write_value` · группа 13

- → references · Uuid · внешний символ
- ← method · PowerBackend · src/power_manager.rs L243

### compare_schemes_diff() · [src/power_manager.rs:266](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L266)

`src_power_manager_compare_schemes_diff` · группа 35

- ← calls · worker_loop() · src/gui.rs L988
- → calls · .list_subgroups() · src/power_manager.rs L1704
- → calls · .list_settings() · src/power_manager.rs L1710
- → calls · .read_value() · src/power_manager.rs L1728
- ← calls · compare_schemes_diff_highlights_differences() · src/power_manager.rs L1916
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ
- → ?calls · format_setting_value() · src/power_manager.rs L484

### audit_scheme() · [src/power_manager.rs:324](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L324)

`src_power_manager_audit_scheme` · группа 13

- ← calls · apply_esports_baseline() · src/power_manager.rs L425
- ← calls · audit_catches_15min_display_off_and_fixes_both_ac_and_dc() · src/power_manager.rs L1763
- → calls · audit_scheme_dyn() · src/power_manager.rs L328
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → references · AuditItem · src/power_manager.rs L231
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ

### audit_scheme_dyn() · [src/power_manager.rs:328](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L328)

`src_power_manager_audit_scheme_dyn` · группа 13

- ← calls · collect_power_state() · src/inspector.rs L480
- ← calls · audit_scheme() · src/power_manager.rs L324
- → calls · .read_value() · src/power_manager.rs L1728
- → references · AuditItem · src/power_manager.rs L231
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ

### format_audit_report() · [src/power_manager.rs:351](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L351)

`src_power_manager_format_audit_report` · группа 13

- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → references · AuditItem · src/power_manager.rs L231
- → references · Uuid · внешний символ

### check_active() · [src/power_manager.rs:389](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L389)

`src_power_manager_check_active` · группа 13

- ← calls · apply_esports_baseline() · src/power_manager.rs L425
- → calls · .active_scheme() · src/power_manager.rs L1693
- ← calls · set_idle_policy() · src/power_manager.rs L396
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ

### set_idle_policy() · [src/power_manager.rs:396](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L396)

`src_power_manager_set_idle_policy` · группа 13

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · idle_policy_rejects_stale_schemes_and_unreadable_values() · src/power_manager.rs L1804
- ← calls · run_quick_toggles() · src/power_manager.rs L1277
- → calls · check_active() · src/power_manager.rs L389
- → calls · .read_value() · src/power_manager.rs L1728
- → calls · .write_value() · src/power_manager.rs L1740
- → calls · .set_active_scheme() · src/power_manager.rs L1699
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ

### apply_esports_baseline() · [src/power_manager.rs:425](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L425)

`src_power_manager_apply_esports_baseline` · группа 13

- ← calls · worker_loop() · src/gui.rs L988
- → calls · check_active() · src/power_manager.rs L389
- → calls · audit_scheme() · src/power_manager.rs L324
- → calls · .write_value() · src/power_manager.rs L1740
- → calls · .set_active_scheme() · src/power_manager.rs L1699
- ← calls · audit_catches_15min_display_off_and_fixes_both_ac_and_dc() · src/power_manager.rs L1763
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → references · Journal · src/journal.rs L9
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ
- ← ?calls · incomplete_power_baseline_never_reports_success_or_creates_missing_settings() · src/power_manager.rs L1818

### format_setting_value() · [src/power_manager.rs:484](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L484)

`src_power_manager_format_setting_value` · группа 35

- → references · SettingKind · src/power_manager.rs L54
- ← ?calls · browse_subgroups_and_settings() · src/power_manager.rs L1162
- ← ?calls · compare_schemes_diff() · src/power_manager.rs L266
- ← ?calls · edit_single_setting() · src/power_manager.rs L1064

### unhide_all_power_settings() · [src/power_manager.rs:501](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L501)

`src_power_manager_unhide_all_power_settings` · группа 5

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → calls · apply_with_backup() · src/registry.rs L346
- ← calls · unhide_creates_reversible_backup_snapshot() · src/power_manager.rs L1835
- → references · Journal · src/journal.rs L9
- → references · RegStore · src/registry.rs L206
- → ?references · ApplyReport · src/registry.rs L233

### to_win_guid() · [src/power_manager.rs:567](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L567)

`src_power_manager_to_win_guid` · группа 19

- ← calls · .list_schemes() · src/power_manager.rs L735
- ← calls · .list_settings() · src/power_manager.rs L787
- ← calls · .list_subgroups() · src/power_manager.rs L766
- ← calls · .read_value() · src/power_manager.rs L821
- ← calls · .set_active_scheme() · src/power_manager.rs L756
- ← calls · .write_value() · src/power_manager.rs L840
- → references · Uuid · внешний символ
- → references · GUID · внешний символ

### from_win_guid() · [src/power_manager.rs:577](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L577)

`src_power_manager_from_win_guid` · группа 19

- ← calls · enumerate_guids() · src/power_manager.rs L643
- ← calls · .active_scheme() · src/power_manager.rs L723
- → references · GUID · внешний символ
- → references · Uuid · внешний символ

### decode_utf16_bytes() · [src/power_manager.rs:581](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L581)

`src_power_manager_decode_utf16_bytes` · группа 19

- → calls · clean() · src/model.rs L73
- ← calls · read_wide_string() · src/power_manager.rs L593

### read_wide_string() · [src/power_manager.rs:593](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L593)

`src_power_manager_read_wide_string` · группа 19

- ← calls · read_description() · src/power_manager.rs L626
- ← calls · read_friendly_name() · src/power_manager.rs L609
- ← calls · read_possible_options() · src/power_manager.rs L681
- → calls · decode_utf16_bytes() · src/power_manager.rs L581

### read_friendly_name() · [src/power_manager.rs:609](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L609)

`src_power_manager_read_friendly_name` · группа 19

- → calls · read_wide_string() · src/power_manager.rs L593
- ← calls · .list_schemes() · src/power_manager.rs L735
- ← calls · .list_settings() · src/power_manager.rs L787
- ← calls · .list_subgroups() · src/power_manager.rs L766
- → references · GUID · внешний символ

### read_description() · [src/power_manager.rs:626](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L626)

`src_power_manager_read_description` · группа 19

- → calls · read_wide_string() · src/power_manager.rs L593
- ← calls · .list_settings() · src/power_manager.rs L787
- → references · GUID · внешний символ

### enumerate_guids() · [src/power_manager.rs:643](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L643)

`src_power_manager_enumerate_guids` · группа 19

- → calls · from_win_guid() · src/power_manager.rs L577
- ← calls · .list_schemes() · src/power_manager.rs L735
- ← calls · .list_settings() · src/power_manager.rs L787
- ← calls · .list_subgroups() · src/power_manager.rs L766
- → references · GUID · внешний символ
- → references · Uuid · внешний символ
- → references · POWER_DATA_ACCESSOR · внешний символ

### read_possible_options() · [src/power_manager.rs:681](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L681)

`src_power_manager_read_possible_options` · группа 19

- → calls · read_wide_string() · src/power_manager.rs L593
- ← calls · read_setting_kind() · src/power_manager.rs L697
- → references · GUID · внешний символ

### read_setting_kind() · [src/power_manager.rs:697](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L697)

`src_power_manager_read_setting_kind` · группа 19

- → calls · read_possible_options() · src/power_manager.rs L681
- ← calls · .list_settings() · src/power_manager.rs L787
- → references · Options · src/power_manager.rs L56
- → references · GUID · внешний символ
- → references · SettingKind · src/power_manager.rs L54

### read_hidden_flag() · [src/power_manager.rs:711](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L711)

`src_power_manager_read_hidden_flag` · группа 19

- → calls · .read_value() · src/power_manager.rs L1728
- ← calls · .list_settings() · src/power_manager.rs L787
- → references · Uuid · внешний символ
- → references · WindowsRegistry · src/registry.rs L224

### WinPowerBackend · [src/power_manager.rs:720](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L720)

`src_power_manager_winpowerbackend` · группа 19

- → implements · PowerBackend · src/power_manager.rs L243
- → method · .active_scheme() · src/power_manager.rs L723
- → method · .list_schemes() · src/power_manager.rs L735
- → method · .set_active_scheme() · src/power_manager.rs L756
- → method · .list_subgroups() · src/power_manager.rs L766
- → method · .list_settings() · src/power_manager.rs L787
- → method · .read_value() · src/power_manager.rs L821
- → method · .write_value() · src/power_manager.rs L840

### .active_scheme() · [src/power_manager.rs:723](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L723)

`src_power_manager_winpowerbackend_active_scheme` · группа 19

- → references · Uuid · внешний символ
- ← method · WinPowerBackend · src/power_manager.rs L720
- → calls · from_win_guid() · src/power_manager.rs L577
- ← calls · .list_schemes() · src/power_manager.rs L735

### .list_schemes() · [src/power_manager.rs:735](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L735)

`src_power_manager_winpowerbackend_list_schemes` · группа 19

- → references · SchemeSummary · src/power_manager.rs L46
- ← method · WinPowerBackend · src/power_manager.rs L720
- → calls · .active_scheme() · src/power_manager.rs L723
- → calls · enumerate_guids() · src/power_manager.rs L643
- → calls · to_win_guid() · src/power_manager.rs L567
- → calls · read_friendly_name() · src/power_manager.rs L609

### .set_active_scheme() · [src/power_manager.rs:756](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L756)

`src_power_manager_winpowerbackend_set_active_scheme` · группа 19

- → references · Uuid · внешний символ
- ← method · WinPowerBackend · src/power_manager.rs L720
- → calls · to_win_guid() · src/power_manager.rs L567

### .list_subgroups() · [src/power_manager.rs:766](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L766)

`src_power_manager_winpowerbackend_list_subgroups` · группа 19

- → references · Uuid · внешний символ
- ← method · WinPowerBackend · src/power_manager.rs L720
- → calls · to_win_guid() · src/power_manager.rs L567
- → calls · enumerate_guids() · src/power_manager.rs L643
- → calls · read_friendly_name() · src/power_manager.rs L609

### .list_settings() · [src/power_manager.rs:787](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L787)

`src_power_manager_winpowerbackend_list_settings` · группа 19

- → references · PowerSettingInfo · src/power_manager.rs L60
- → references · Uuid · внешний символ
- ← method · WinPowerBackend · src/power_manager.rs L720
- → calls · to_win_guid() · src/power_manager.rs L567
- → calls · enumerate_guids() · src/power_manager.rs L643
- → calls · read_friendly_name() · src/power_manager.rs L609
- → calls · read_description() · src/power_manager.rs L626
- → calls · .read_value() · src/power_manager.rs L821
- → calls · read_setting_kind() · src/power_manager.rs L697
- → calls · read_hidden_flag() · src/power_manager.rs L711

### .read_value() · [src/power_manager.rs:821](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L821)

`src_power_manager_winpowerbackend_read_value` · группа 19

- → references · Uuid · внешний символ
- ← method · WinPowerBackend · src/power_manager.rs L720
- ← calls · .list_settings() · src/power_manager.rs L787
- → calls · to_win_guid() · src/power_manager.rs L567

### .write_value() · [src/power_manager.rs:840](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L840)

`src_power_manager_winpowerbackend_write_value` · группа 19

- → references · Uuid · внешний символ
- ← method · WinPowerBackend · src/power_manager.rs L720
- → calls · to_win_guid() · src/power_manager.rs L567

### PowerSubgroupData · [src/power_manager.rs:910](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L910)

`src_power_manager_powersubgroupdata` · группа 35

- → references · Uuid · внешний символ
- ← references · ExovanceGuiApp · src/gui.rs L266
- ← references · WorkerEvent · src/gui.rs L247
- ← references · load_full_scheme_tree() · src/power_manager.rs L918
- → references · PowerSettingInfo · src/power_manager.rs L60

### load_full_scheme_tree() · [src/power_manager.rs:918](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L918)

`src_power_manager_load_full_scheme_tree` · группа 35

- ← calls · worker_loop() · src/gui.rs L988
- → calls · .list_subgroups() · src/power_manager.rs L1704
- → calls · .list_settings() · src/power_manager.rs L1710
- ← calls · rust_power_scheme_manager_tree_visibility_and_safety_work() · src/power_manager.rs L1932
- → references · PowerSubgroupData · src/power_manager.rs L910
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ

### extract_first_guid() · [src/power_manager.rs:935](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L935)

`src_power_manager_extract_first_guid` · группа 34

- ← calls · duplicate_scheme() · src/power_manager.rs L955
- ← calls · import_scheme_pow() · src/power_manager.rs L1014
- ← calls · rust_power_scheme_manager_tree_visibility_and_safety_work() · src/power_manager.rs L1932
- → references · Uuid · внешний символ

### duplicate_scheme() · [src/power_manager.rs:955](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L955)

`src_power_manager_duplicate_scheme` · группа 34

- ← calls · worker_loop() · src/gui.rs L988
- → calls · run() · src/host.rs L220
- → calls · extract_first_guid() · src/power_manager.rs L935
- → references · Uuid · внешний символ

### rename_scheme() · [src/power_manager.rs:966](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L966)

`src_power_manager_rename_scheme` · группа 34

- ← calls · worker_loop() · src/gui.rs L988
- → calls · clean() · src/model.rs L73
- → calls · run() · src/host.rs L220
- → references · Uuid · внешний символ

### delete_scheme() · [src/power_manager.rs:980](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L980)

`src_power_manager_delete_scheme` · группа 34

- ← calls · worker_loop() · src/gui.rs L988
- → calls · .active_scheme() · src/power_manager.rs L1693
- → calls · run() · src/host.rs L220
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ
- ← ?calls · rust_power_scheme_manager_tree_visibility_and_safety_work() · src/power_manager.rs L1932

### export_scheme_pow() · [src/power_manager.rs:991](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L991)

`src_power_manager_export_scheme_pow` · группа 34

- ← calls · worker_loop() · src/gui.rs L988
- → calls · run() · src/host.rs L220
- → references · Uuid · внешний символ

### import_scheme_pow() · [src/power_manager.rs:1014](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1014)

`src_power_manager_import_scheme_pow` · группа 34

- ← calls · worker_loop() · src/gui.rs L988
- → calls · run() · src/host.rs L220
- → calls · extract_first_guid() · src/power_manager.rs L935
- → references · Uuid · внешний символ

### set_setting_visibility() · [src/power_manager.rs:1028](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1028)

`src_power_manager_set_setting_visibility` · группа 34

- ← calls · worker_loop() · src/gui.rs L988
- ← calls · rust_power_scheme_manager_tree_visibility_and_safety_work() · src/power_manager.rs L1932
- → calls · apply_with_backup() · src/registry.rs L346
- → references · Uuid · внешний символ
- → references · RegStore · src/registry.rs L206
- → ?references · ApplyReport · src/registry.rs L233

### active_scheme_label() · [src/power_manager.rs:1053](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1053)

`src_power_manager_active_scheme_label` · группа 13

- → calls · .active_scheme() · src/power_manager.rs L1693
- → calls · .list_schemes() · src/power_manager.rs L1696
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → references · Uuid · внешний символ
- → references · PowerBackend · src/power_manager.rs L243

### edit_single_setting() · [src/power_manager.rs:1064](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1064)

`src_power_manager_edit_single_setting` · группа 13

- ← calls · browse_subgroups_and_settings() · src/power_manager.rs L1162
- → calls · .write_value() · src/power_manager.rs L1740
- → calls · .set_active_scheme() · src/power_manager.rs L1699
- → calls · .read_value() · src/power_manager.rs L1728
- → references · Journal · src/journal.rs L9
- → references · PowerBackend · src/power_manager.rs L243
- → references · PowerSettingInfo · src/power_manager.rs L60
- → references · Uuid · внешний символ
- → references · Ui · src/ui.rs L244
- → ?calls · format_setting_value() · src/power_manager.rs L484

### browse_subgroups_and_settings() · [src/power_manager.rs:1162](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1162)

`src_power_manager_browse_subgroups_and_settings` · группа 35

- → calls · .list_subgroups() · src/power_manager.rs L1704
- → calls · .list_settings() · src/power_manager.rs L1710
- → calls · .read_value() · src/power_manager.rs L1728
- → calls · edit_single_setting() · src/power_manager.rs L1064
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → references · Journal · src/journal.rs L9
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ
- → references · Ui · src/ui.rs L244
- → ?calls · format_setting_value() · src/power_manager.rs L484

### run_quick_toggles() · [src/power_manager.rs:1277](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1277)

`src_power_manager_run_quick_toggles` · группа 13

- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → calls · .read_value() · src/power_manager.rs L1728
- → calls · set_idle_policy() · src/power_manager.rs L396
- → calls · .write_value() · src/power_manager.rs L1740
- → calls · .set_active_scheme() · src/power_manager.rs L1699
- → references · Journal · src/journal.rs L9
- → references · PowerBackend · src/power_manager.rs L243
- → references · Uuid · внешний символ
- → references · Ui · src/ui.rs L244

### run_power_manager_menu() · [src/power_manager.rs:1442](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1442)

`src_power_manager_run_power_manager_menu` · группа 13

- → calls · active_scheme_label() · src/power_manager.rs L1053
- → calls · audit_scheme() · src/power_manager.rs L324
- → calls · format_audit_report() · src/power_manager.rs L351
- → calls · apply_esports_baseline() · src/power_manager.rs L425
- → calls · run_quick_toggles() · src/power_manager.rs L1277
- → calls · browse_subgroups_and_settings() · src/power_manager.rs L1162
- → calls · .list_schemes() · src/power_manager.rs L1696
- → calls · .set_active_scheme() · src/power_manager.rs L1699
- → calls · compare_schemes_diff() · src/power_manager.rs L266
- → calls · unhide_all_power_settings() · src/power_manager.rs L501
- → calls · format_apply_summary() · src/registry.rs L657
- ← calls · run_power_menu() · src/power.rs L462
- → references · Journal · src/journal.rs L9
- → references · Ui · src/ui.rs L244

### baseline_by_subgroup() · [src/power_manager.rs:1655](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1655)

`src_power_manager_baseline_by_subgroup` · группа 5

- → references · BaselineExpectation · src/power_manager.rs L72
- → references · Uuid · внешний символ

### PowerValueMap · [src/power_manager.rs:1668](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1668)

`src_power_manager_powervaluemap` · группа 13

- ← references · MockPowerBackend · src/power_manager.rs L1670

### MockPowerBackend · [src/power_manager.rs:1670](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1670)

`src_power_manager_mockpowerbackend` · группа 13

- → references · Uuid · внешний символ
- → references · PowerValueMap · src/power_manager.rs L1668
- → references · SchemeSummary · src/power_manager.rs L46
- → implements · PowerBackend · src/power_manager.rs L243
- → method · .with_scheme() · src/power_manager.rs L1678
- → method · .active_scheme() · src/power_manager.rs L1693
- → method · .list_schemes() · src/power_manager.rs L1696
- → method · .set_active_scheme() · src/power_manager.rs L1699
- → method · .list_subgroups() · src/power_manager.rs L1704
- → method · .list_settings() · src/power_manager.rs L1710
- → method · .read_value() · src/power_manager.rs L1728
- → method · .write_value() · src/power_manager.rs L1740

### .with_scheme() · [src/power_manager.rs:1678](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1678)

`src_power_manager_mockpowerbackend_with_scheme` · группа 13

- ← calls · audit_catches_15min_display_off_and_fixes_both_ac_and_dc() · src/power_manager.rs L1763
- ← calls · compare_schemes_diff_highlights_differences() · src/power_manager.rs L1916
- ← calls · idle_policy_rejects_stale_schemes_and_unreadable_values() · src/power_manager.rs L1804
- ← calls · incomplete_power_baseline_never_reports_success_or_creates_missing_settings() · src/power_manager.rs L1818
- ← calls · rust_power_scheme_manager_tree_visibility_and_safety_work() · src/power_manager.rs L1932
- → references · Uuid · внешний символ
- ← method · MockPowerBackend · src/power_manager.rs L1670

### .active_scheme() · [src/power_manager.rs:1693](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1693)

`src_power_manager_mockpowerbackend_active_scheme` · группа 13

- ← calls · active_scheme_label() · src/power_manager.rs L1053
- ← calls · check_active() · src/power_manager.rs L389
- ← calls · delete_scheme() · src/power_manager.rs L980
- → references · Uuid · внешний символ
- ← method · MockPowerBackend · src/power_manager.rs L1670

### .list_schemes() · [src/power_manager.rs:1696](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1696)

`src_power_manager_mockpowerbackend_list_schemes` · группа 13

- ← calls · active_scheme_label() · src/power_manager.rs L1053
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- → references · SchemeSummary · src/power_manager.rs L46
- ← method · MockPowerBackend · src/power_manager.rs L1670

### .set_active_scheme() · [src/power_manager.rs:1699](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1699)

`src_power_manager_mockpowerbackend_set_active_scheme` · группа 13

- ← calls · apply_esports_baseline() · src/power_manager.rs L425
- ← calls · edit_single_setting() · src/power_manager.rs L1064
- ← calls · run_power_manager_menu() · src/power_manager.rs L1442
- ← calls · run_quick_toggles() · src/power_manager.rs L1277
- ← calls · set_idle_policy() · src/power_manager.rs L396
- → references · Uuid · внешний символ
- ← method · MockPowerBackend · src/power_manager.rs L1670

### .list_subgroups() · [src/power_manager.rs:1704](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1704)

`src_power_manager_mockpowerbackend_list_subgroups` · группа 35

- ← calls · browse_subgroups_and_settings() · src/power_manager.rs L1162
- ← calls · compare_schemes_diff() · src/power_manager.rs L266
- ← calls · load_full_scheme_tree() · src/power_manager.rs L918
- → references · Uuid · внешний символ
- ← method · MockPowerBackend · src/power_manager.rs L1670

### .list_settings() · [src/power_manager.rs:1710](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1710)

`src_power_manager_mockpowerbackend_list_settings` · группа 35

- ← calls · browse_subgroups_and_settings() · src/power_manager.rs L1162
- ← calls · compare_schemes_diff() · src/power_manager.rs L266
- ← calls · load_full_scheme_tree() · src/power_manager.rs L918
- → references · PowerSettingInfo · src/power_manager.rs L60
- → references · Uuid · внешний символ
- ← method · MockPowerBackend · src/power_manager.rs L1670

### .read_value() · [src/power_manager.rs:1728](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1728)

`src_power_manager_mockpowerbackend_read_value` · группа 13

- ← calls · audit_scheme_dyn() · src/power_manager.rs L328
- ← calls · browse_subgroups_and_settings() · src/power_manager.rs L1162
- ← calls · compare_schemes_diff() · src/power_manager.rs L266
- ← calls · edit_single_setting() · src/power_manager.rs L1064
- ← calls · embedded_exovance_v2_pow_imports_and_matches_baseline_when_elevated() · src/power_manager.rs L1871
- ← calls · read_hidden_flag() · src/power_manager.rs L711
- ← calls · run_quick_toggles() · src/power_manager.rs L1277
- ← calls · set_idle_policy() · src/power_manager.rs L396
- → references · Uuid · внешний символ
- ← method · MockPowerBackend · src/power_manager.rs L1670

### .write_value() · [src/power_manager.rs:1740](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1740)

`src_power_manager_mockpowerbackend_write_value` · группа 13

- ← calls · apply_esports_baseline() · src/power_manager.rs L425
- ← calls · edit_single_setting() · src/power_manager.rs L1064
- ← calls · run_quick_toggles() · src/power_manager.rs L1277
- ← calls · set_idle_policy() · src/power_manager.rs L396
- → references · Uuid · внешний символ
- ← method · MockPowerBackend · src/power_manager.rs L1670

### audit_catches_15min_display_off_and_fixes_both_ac_and_dc() · [src/power_manager.rs:1763](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1763)

`src_power_manager_audit_catches_15min_display_off_and_fixes_both_ac_and_dc` · группа 13

- → calls · .with_scheme() · src/power_manager.rs L1678
- → calls · audit_scheme() · src/power_manager.rs L324
- → calls · apply_esports_baseline() · src/power_manager.rs L425

### idle_policy_rejects_stale_schemes_and_unreadable_values() · [src/power_manager.rs:1804](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1804)

`src_power_manager_idle_policy_rejects_stale_schemes_and_unreadable_values` · группа 13

- → calls · .with_scheme() · src/power_manager.rs L1678
- → calls · set_idle_policy() · src/power_manager.rs L396

### incomplete_power_baseline_never_reports_success_or_creates_missing_settings() · [src/power_manager.rs:1818](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1818)

`src_power_manager_incomplete_power_baseline_never_reports_success_or_creates_missing_settings` · группа 13

- → calls · .with_scheme() · src/power_manager.rs L1678
- → ?calls · apply_esports_baseline() · src/power_manager.rs L425

### unhide_creates_reversible_backup_snapshot() · [src/power_manager.rs:1835](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1835)

`src_power_manager_unhide_creates_reversible_backup_snapshot` · группа 5

- → calls · unhide_all_power_settings() · src/power_manager.rs L501

### embedded_exovance_v2_pow_imports_and_matches_baseline_when_elevated() · [src/power_manager.rs:1871](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1871)

`src_power_manager_embedded_exovance_v2_pow_imports_and_matches_baseline_when_elevated` · группа 34

- → calls · is_admin() · src/host.rs L79
- → calls · run() · src/host.rs L220
- → calls · .read_value() · src/power_manager.rs L1728

### compare_schemes_diff_highlights_differences() · [src/power_manager.rs:1916](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1916)

`src_power_manager_compare_schemes_diff_highlights_differences` · группа 35

- → calls · .with_scheme() · src/power_manager.rs L1678
- → calls · compare_schemes_diff() · src/power_manager.rs L266

### rust_power_scheme_manager_tree_visibility_and_safety_work() · [src/power_manager.rs:1932](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/power_manager.rs#L1932)

`src_power_manager_rust_power_scheme_manager_tree_visibility_and_safety_work` · группа 34

- → calls · .with_scheme() · src/power_manager.rs L1678
- → calls · load_full_scheme_tree() · src/power_manager.rs L918
- → calls · extract_first_guid() · src/power_manager.rs L935
- → calls · set_setting_visibility() · src/power_manager.rs L1028
- → ?calls · delete_scheme() · src/power_manager.rs L980
