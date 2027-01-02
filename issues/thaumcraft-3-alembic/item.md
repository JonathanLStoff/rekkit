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

# thaumrust_3: the alembic and magic mirror miss /setblock and /fill, which skip pre_remove_side_effects

Both queue their spill or drop in pre_remove_side_effects, and horizon places a command's block with UPDATE_SKIP_BLOCK_ENTITY_SIDEEFFECTS (horizon-client commands/mod.rs:3010-3063). A mirror removed by a command would not unlink its partner. Found by reading, not played; block_changed_by hears of it.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

Now part of tc3-wire-3.
