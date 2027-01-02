---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: wire the typing hooks in lib.rs (screen_key_pressed_pre -> field::key, screen_char_typed_pre -> field::typed, client_tick_pre -> field::send)

field.rs has key, typed and send but lib.rs does not call them, so the radius field cannot take typed digits. Not in this ticket's owned files; the module carries a dead_code expect until it is wired.
