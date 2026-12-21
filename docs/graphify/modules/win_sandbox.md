# src/win_sandbox.rs

Изолированное создание временного HKCU, проверка 0 и отсутствия, откат и очистка.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Требуют проверки** · src/registry.rs (4)

## Пройденные тесты этого файла

- ‘win_sandbox::isolated_hkcu_backup_readback_and_restore_absent_vs_zero’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### win_sandbox.rs · [src/win_sandbox.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs#L1)

`src_win_sandbox` · группа 21


### TestKey · [src/win_sandbox.rs:17](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs#L17)

`src_win_sandbox_testkey` · группа 21

- → method · .create() · src/win_sandbox.rs L20
- → method · .drop() · src/win_sandbox.rs L50

### .create() · [src/win_sandbox.rs:20](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs#L20)

`src_win_sandbox_testkey_create` · группа 21

- ← calls · isolated_hkcu_backup_readback_and_restore_absent_vs_zero() · src/win_sandbox.rs L64
- ← method · TestKey · src/win_sandbox.rs L17

### .drop() · [src/win_sandbox.rs:50](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs#L50)

`src_win_sandbox_testkey_drop` · группа 21

- ← method · TestKey · src/win_sandbox.rs L17

### Backups · [src/win_sandbox.rs:56](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs#L56)

`src_win_sandbox_backups` · группа 21

- ← references · isolated_hkcu_backup_readback_and_restore_absent_vs_zero() · src/win_sandbox.rs L64
- → method · .drop() · src/win_sandbox.rs L58

### .drop() · [src/win_sandbox.rs:58](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs#L58)

`src_win_sandbox_backups_drop` · группа 21

- ← method · Backups · src/win_sandbox.rs L56

### isolated_hkcu_backup_readback_and_restore_absent_vs_zero() · [src/win_sandbox.rs:64](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/win_sandbox.rs#L64)

`src_win_sandbox_isolated_hkcu_backup_readback_and_restore_absent_vs_zero` · группа 21

- → calls · .create() · src/win_sandbox.rs L20
- → references · Backups · src/win_sandbox.rs L56
- → ?calls · apply_with_backup() · src/registry.rs L346
- → ?calls · read_backup_snapshot() · src/registry.rs L522
- → ?calls · restore_backup_file() · src/registry.rs L537
- → ?references · Dword · src/registry.rs L27
