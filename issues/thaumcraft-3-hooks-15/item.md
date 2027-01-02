---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: hooks crate fails clippy with -D warnings

Unused: blocks/alembic.rs:27 add, blocks/marker.rs:32 around, client/particle_block.rs:93 smoke_spiral, entities/special_items.rs:55 Target::Point, items/casting_wand.rs:114 spend_quietly, research.rs:93 has_requirements and :174 client_has_requirements, worldgen/villager.rs:56 spawn_wizard (so nothing calls it yet to put a wizard in the tower). Lints: blocks/crucible.rs:86 useless into_iter, entities/special_items.rs:791 collapsible if.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
