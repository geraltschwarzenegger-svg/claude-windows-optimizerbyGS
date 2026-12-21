# src/review_data.rs

Только искусственный набор для --demo-review. Числа и название GPU на снимках не относятся к компьютеру владельца.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/review_data.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/inspector.rs (1), src/tweaks.rs (1)

**Входящие явные связи** · src/gui.rs (1)

**Требуют проверки** · src/inspector.rs (1)

## Действия

- Окно · Демо и снимки — Studio

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### review_data.rs · [src/review_data.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/review_data.rs#L1)

`src_review_data` · группа 2


### snapshot() · [src/review_data.rs:3](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/review_data.rs#L3)

`src_review_data_snapshot` · группа 12

- ← calls · .new() · src/gui.rs L513
- → calls · collect_snapshot_with_store() · src/inspector.rs L694
- → calls · game_bar_disable_ops() · src/tweaks.rs L200
- → ?references · FullPcSnapshot · src/inspector.rs L220
