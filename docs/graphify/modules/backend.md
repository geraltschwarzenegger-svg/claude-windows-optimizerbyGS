# src/backend.rs

Только тесты прежних сообщений терминала. Запуск интерпретатора исключён.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/model.rs (2)

## Пройденные тесты этого файла

- ‘backend::tests::malformed_protocol_and_unknown_requests_fail_closed’
- ‘backend::tests::menu_reply_serializes_original_index_not_an_expression’
- ‘backend::tests::only_authenticated_prefix_can_open_a_menu’

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### backend.rs · [src/backend.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L1)

`src_backend` · группа 2


### Event · [src/backend.rs:5](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L5)

`src_backend_event` · группа 2

- → references · Request · src/model.rs L52
- ← references · parse_line() · src/backend.rs L10
- → case_of · Output · src/backend.rs L6
- → case_of · Request · src/backend.rs L7
- → case_of · PipeError · src/backend.rs L8

### Output · [src/backend.rs:6](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L6)

`src_backend_event_output` · группа 2

- ← references · parse_line() · src/backend.rs L10
- ← case_of · Event · src/backend.rs L5

### Request · [src/backend.rs:7](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L7)

`src_backend_event_request` · группа 2

- ← case_of · Event · src/backend.rs L5

### PipeError · [src/backend.rs:8](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L8)

`src_backend_event_pipeerror` · группа 2

- ← case_of · Event · src/backend.rs L5

### parse_line() · [src/backend.rs:10](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L10)

`src_backend_parse_line` · группа 2

- ← calls · only_authenticated_prefix_can_open_a_menu() · src/backend.rs L28
- → calls · clean() · src/model.rs L73
- → references · Output · src/backend.rs L6
- → references · Event · src/backend.rs L5
- ← ?calls · malformed_protocol_and_unknown_requests_fail_closed() · src/backend.rs L33

### only_authenticated_prefix_can_open_a_menu() · [src/backend.rs:28](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L28)

`src_backend_only_authenticated_prefix_can_open_a_menu` · группа 2

- → calls · parse_line() · src/backend.rs L10

### malformed_protocol_and_unknown_requests_fail_closed() · [src/backend.rs:33](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L33)

`src_backend_malformed_protocol_and_unknown_requests_fail_closed` · группа 2

- → ?calls · parse_line() · src/backend.rs L10

### menu_reply_serializes_original_index_not_an_expression() · [src/backend.rs:38](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/backend.rs#L38)

`src_backend_menu_reply_serializes_original_index_not_an_expression` · группа 2
