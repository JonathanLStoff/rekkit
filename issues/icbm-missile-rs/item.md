---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: missile.rs does not pass clippy -D warnings (fire never used, collapsible if at L250, needless deref at L274)

These block the whole rustbm hooks crate's clippy check, so the radar's lints cannot be confirmed. missile.rs is owned by another worker.
