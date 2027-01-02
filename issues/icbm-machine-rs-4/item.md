---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: machine.rs DRAIN_TICKS is 200, the original's EMP disable is 400 ticks

ExDianCiWave.java:46 calls onDisable(400); glue/machine.rs:15 has 200 marked as a guess. Not edited (not this ticket's file).
