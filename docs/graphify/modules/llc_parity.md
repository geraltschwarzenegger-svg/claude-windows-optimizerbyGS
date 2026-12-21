# src/llc_parity.rs

Статические проверки соответствия массивов значениям из CMD. Только тесты. Не устанавливают полное соответствие интерфейсу LLC.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/network.rs (2)

**Требуют проверки** · src/tweaks.rs (18), src/gpu.rs (1)

## Пройденные тесты этого файла

- ‘llc_parity::gpu_network_and_service_arrays_match_both_menus’
- ‘llc_parity::windows_arrays_match_both_menus’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### llc_parity.rs · [src/llc_parity.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L1)

`src_llc_parity` · группа 1


### block() · [src/llc_parity.rs:10](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L10)

`src_llc_parity_block` · группа 1

- ← calls · compare_devices() · src/llc_parity.rs L108
- ← calls · compare_windows() · src/llc_parity.rs L40

### fields() · [src/llc_parity.rs:19](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L19)

`src_llc_parity_fields` · группа 1

- ← calls · compare_devices() · src/llc_parity.rs L108
- ← calls · compare_windows() · src/llc_parity.rs L40

### number() · [src/llc_parity.rs:32](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L32)

`src_llc_parity_number` · группа 1

- ← calls · compare_devices() · src/llc_parity.rs L108
- ← calls · compare_windows() · src/llc_parity.rs L40

### compare_windows() · [src/llc_parity.rs:40](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L40)

`src_llc_parity_compare_windows` · группа 1

- → calls · block() · src/llc_parity.rs L10
- → calls · fields() · src/llc_parity.rs L19
- → calls · number() · src/llc_parity.rs L32
- ← calls · windows_arrays_match_both_menus() · src/llc_parity.rs L183
- → ?calls · game_bar_disable_ops() · src/tweaks.rs L200
- → ?calls · game_bar_enable_ops() · src/tweaks.rs L204
- → ?calls · game_mode_disable_ops() · src/tweaks.rs L221
- → ?calls · game_mode_enable_ops() · src/tweaks.rs L225
- → ?calls · fso_enable_ops() · src/tweaks.rs L139
- → ?calls · fso_disable_ops() · src/tweaks.rs L126
- → ?calls · clock_interrupts_core0_ops() · src/tweaks.rs L259
- → ?calls · win32_priority_separation_ops() · src/tweaks.rs L249
- → ?calls · hags_enable_ops() · src/tweaks.rs L229
- → ?calls · hags_disable_ops() · src/tweaks.rs L239
- → ?calls · mouse_acceleration_disable_ops() · src/tweaks.rs L410
- → ?calls · uac_disable_ops() · src/tweaks.rs L70
- → ?calls · uac_enable_ops() · src/tweaks.rs L88
- → ?calls · notifications_disable_ops() · src/tweaks.rs L421
- → ?calls · mmcss_enable_ops() · src/tweaks.rs L296
- → ?calls · mmcss_disable_ops() · src/tweaks.rs L306
- → ?calls · mmcss_optimize_ops() · src/tweaks.rs L316
- → ?calls · mmcss_fix_audio_stutters_ops() · src/tweaks.rs L381

### compare_devices() · [src/llc_parity.rs:108](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L108)

`src_llc_parity_compare_devices` · группа 1

- → calls · block() · src/llc_parity.rs L10
- → calls · fields() · src/llc_parity.rs L19
- → calls · number() · src/llc_parity.rs L32
- → calls · discover_wired_adapters() · src/network.rs L363
- → calls · build_network_ops() · src/network.rs L532
- ← calls · gpu_network_and_service_arrays_match_both_menus() · src/llc_parity.rs L190
- → ?calls · gpu_entries() · src/gpu.rs L559

### windows_arrays_match_both_menus() · [src/llc_parity.rs:183](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L183)

`src_llc_parity_windows_arrays_match_both_menus` · группа 1

- → calls · menus() · src/llc_parity.rs L196
- → calls · compare_windows() · src/llc_parity.rs L40

### gpu_network_and_service_arrays_match_both_menus() · [src/llc_parity.rs:190](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L190)

`src_llc_parity_gpu_network_and_service_arrays_match_both_menus` · группа 1

- → calls · menus() · src/llc_parity.rs L196
- → calls · compare_devices() · src/llc_parity.rs L108

### menus() · [src/llc_parity.rs:196](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/llc_parity.rs#L196)

`src_llc_parity_menus` · группа 1

- ← calls · gpu_network_and_service_arrays_match_both_menus() · src/llc_parity.rs L190
- ← calls · windows_arrays_match_both_menus() · src/llc_parity.rs L183
