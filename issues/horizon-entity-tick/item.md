---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: entity_tick_pre docs disagree about projectiles

hooks/entity_tick_pre.rs says projectiles are told; the entity_tick_each docs in parts/entities.rs:324 say projectiles do not currently fire these hooks.
