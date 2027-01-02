---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: machine.rs set_ivec3 unused and radar.rs:96 needless borrow fail clippy

clippy -D warnings stops on lints in files another worker owns.
