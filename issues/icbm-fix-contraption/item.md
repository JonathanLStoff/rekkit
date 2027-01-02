---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: fix contraption.rs tick_block signature so clippy can run on rustbm hooks

glue/contraption.rs:56 implements tick_block with ServerHost where the trait expects LevelWriteHost, so cargo clippy -D warnings fails for the whole crate; radar.rs lints are unchecked until fixed.
