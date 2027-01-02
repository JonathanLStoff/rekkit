---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# scripts/pack_mod.py refuses render_shape, a block property Horizon supports

check-mods says: unknown block properties ['render_shape'], but horizon-mod-package content.rs:192 has it in BlockProperties (test at :4283). Once allowed, crystal_core can use "render_shape": "ENTITYBLOCK_ANIMATED" in properties in place of the empty model crystal_core_world.
