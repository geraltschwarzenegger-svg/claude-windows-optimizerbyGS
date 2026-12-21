# src/demo_review.rs

Клавиатура, логические размеры и снимки реального окна. Нужен новый абсолютный путь и --demo.

[Код](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs) · [Индекс](../MODULES.md) · [Проверки](../TESTS.md)

**Исходящие явные связи** · src/gui.rs (1)

**Входящие явные связи** · src/gui.rs (4)

**Требуют проверки** · src/gui.rs (1)

## Действия

- Окно · Демо и снимки — Studio

## Индекс узлов

Стрелки показывают ориентацию записей в JSON. В список включены связи calls, references, method и другие, кроме contains и imports_from. Знак ? отмечает вывод Graphify. Все связи доступны в graph.json.

### demo_review.rs · [src/demo_review.rs:1](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L1)

`src_demo_review` · группа 26


### SCALES · [src/demo_review.rs:13](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L13)

`src_demo_review_scales` · группа 26


### SIZE · [src/demo_review.rs:14](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L14)

`src_demo_review_size` · группа 26


### STEPS · [src/demo_review.rs:15](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L15)

`src_demo_review_steps` · группа 26

- → references · Key · внешний символ
- → references · NavTab · src/gui.rs L74

### viewport() · [src/demo_review.rs:27](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L27)

`src_demo_review_viewport` · группа 26

- ← calls · run() · src/gui.rs L330
- → references · ViewportBuilder · внешний символ

### Phase · [src/demo_review.rs:36](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L36)

`src_demo_review_phase` · группа 30

- ← references · Review · src/demo_review.rs L47
- → case_of · Start · src/demo_review.rs L37
- → case_of · Resize · src/demo_review.rs L38
- → case_of · Focus · src/demo_review.rs L39
- → case_of · Press · src/demo_review.rs L40
- → case_of · Release · src/demo_review.rs L41
- → case_of · Settle · src/demo_review.rs L42
- → case_of · Capture · src/demo_review.rs L43
- → case_of · Closed · src/demo_review.rs L44

### Start · [src/demo_review.rs:37](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L37)

`src_demo_review_phase_start` · группа 30

- ← case_of · Phase · src/demo_review.rs L36

### Resize · [src/demo_review.rs:38](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L38)

`src_demo_review_phase_resize` · группа 30

- ← case_of · Phase · src/demo_review.rs L36

### Focus · [src/demo_review.rs:39](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L39)

`src_demo_review_phase_focus` · группа 30

- ← references · .review_input() · src/demo_review.rs L176
- ← references · .advance() · src/demo_review.rs L66
- ← case_of · Phase · src/demo_review.rs L36

### Press · [src/demo_review.rs:40](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L40)

`src_demo_review_phase_press` · группа 30

- ← case_of · Phase · src/demo_review.rs L36

### Release · [src/demo_review.rs:41](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L41)

`src_demo_review_phase_release` · группа 30

- ← case_of · Phase · src/demo_review.rs L36

### Settle · [src/demo_review.rs:42](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L42)

`src_demo_review_phase_settle` · группа 30

- ← references · .review_input() · src/demo_review.rs L176
- ← case_of · Phase · src/demo_review.rs L36

### Capture · [src/demo_review.rs:43](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L43)

`src_demo_review_phase_capture` · группа 30

- ← case_of · Phase · src/demo_review.rs L36

### Closed · [src/demo_review.rs:44](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L44)

`src_demo_review_phase_closed` · группа 30

- ← case_of · Phase · src/demo_review.rs L36

### Review · [src/demo_review.rs:47](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L47)

`src_demo_review_review` · группа 32

- → references · Phase · src/demo_review.rs L36
- → references · Id · внешний символ
- → method · .fail() · src/demo_review.rs L151
- → method · .new() · src/demo_review.rs L56
- → method · .advance() · src/demo_review.rs L66
- ← ?references · ExovanceGuiApp · src/gui.rs L266

### .new() · [src/demo_review.rs:56](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L56)

`src_demo_review_review_new` · группа 32

- ← method · Review · src/demo_review.rs L47

### .advance() · [src/demo_review.rs:66](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L66)

`src_demo_review_review_advance` · группа 32

- ← calls · .review_frame() · src/demo_review.rs L222
- → calls · write_png() · src/demo_review.rs L158
- → references · Focus · src/demo_review.rs L39
- → references · Context · внешний символ
- ← method · Review · src/demo_review.rs L47

### .fail() · [src/demo_review.rs:151](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L151)

`src_demo_review_review_fail` · группа 32

- ← calls · .review_end() · src/demo_review.rs L237
- ← calls · .review_frame() · src/demo_review.rs L222
- → references · Context · внешний символ
- ← method · Review · src/demo_review.rs L47

### write_png() · [src/demo_review.rs:158](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L158)

`src_demo_review_write_png` · группа 32

- ← calls · .advance() · src/demo_review.rs L66
- → references · ColorImage · внешний символ

### ExovanceGuiApp · [src/demo_review.rs:173](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L173)

`src_demo_review_exovanceguiapp` · группа 32

- → method · .review_input() · src/demo_review.rs L176
- → method · .review_frame() · src/demo_review.rs L222
- → method · .review_end() · src/demo_review.rs L237

### .review_input() · [src/demo_review.rs:176](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L176)

`src_demo_review_exovanceguiapp_review_input` · группа 30

- ← calls · .raw_input_hook() · src/gui.rs L2163
- → references · Focus · src/demo_review.rs L39
- → references · Settle · src/demo_review.rs L42
- → references · RawInput · внешний символ
- ← method · ExovanceGuiApp · src/demo_review.rs L173

### .review_frame() · [src/demo_review.rs:222](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L222)

`src_demo_review_exovanceguiapp_review_frame` · группа 32

- → calls · .fail() · src/demo_review.rs L151
- → calls · .advance() · src/demo_review.rs L66
- ← calls · .update() · src/gui.rs L2166
- → references · Context · внешний символ
- ← method · ExovanceGuiApp · src/demo_review.rs L173

### .review_end() · [src/demo_review.rs:237](https://github.com/geraltschwarzenegger-svg/claude-windows-optimizerbyGS/blob/84f19c02a5beb3df6c161e61fbf339a4dfba1a20/Exovance-Studio/src/demo_review.rs#L237)

`src_demo_review_exovanceguiapp_review_end` · группа 32

- → calls · .fail() · src/demo_review.rs L151
- ← calls · .update() · src/gui.rs L2166
- → references · Context · внешний символ
- ← method · ExovanceGuiApp · src/demo_review.rs L173
