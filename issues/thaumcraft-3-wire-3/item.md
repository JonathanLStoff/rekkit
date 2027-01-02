---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: wire the projectiles into hooks/src/lib.rs

lib.rs registers nothing. It needs entities::register, hears_projectile_impacts and entity_tick_listened set to true, projectile_impact, entity_tick_pre, dispense_item for the alumentum item, register_entity_renderers and register_entity_render_state_modifiers calling the functions named in the notes. No projectile scenario can pass before that.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Done since: built, decided or fixed by a later ticket (lk-register, aura-8, angry, firebat, golem-4, falling, the tool fixes), or the same as another open issue.
