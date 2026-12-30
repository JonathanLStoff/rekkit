---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: wire the blast hooks in lib.rs and glue/mod.rs

lib.rs needs level_tick_post calling glue::blast::tick(host, event.level) and level_save calling glue::blast::save; blast_of needs its Kind match. Nothing runs until then.
