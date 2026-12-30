---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: glue must leave the explosive's own entity out of the ender's bodies

ExWan.doBaoZha pulls every lq entity except explosionSource; if the source is in the bodies list the explosive is pulled and sent to the End.
