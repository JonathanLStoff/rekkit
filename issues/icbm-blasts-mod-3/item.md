---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-5-extract
---

# rustbm: blasts/mod.rs Running::tick does not write World.center back to Running.center

Running::tick copies self.center into World and never copies it back, so a blast that moves its centre (the S-mine flies up) loses the move every tick. Fix in blasts/mod.rs: after the call, self.center = w.center.
