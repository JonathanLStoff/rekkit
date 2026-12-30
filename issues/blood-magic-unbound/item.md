---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: unbound crystal does not cast when its spell table is in another dimension or an unloaded chunk

BlankSpell takes DimensionManager.getWorld(dimensionId) and getTileEntity, which loads the chunk, so the crystal works far from its table. Crystal::use_item in mods/blood_magic/hooks/src/glue/spell_items.rs refuses both, and its comment calls that original behaviour. The heart and altar reads need the linked level (Game::at with host.level(dimension), level_load_chunk first) while the effects run in the player's level. level_load_chunk blocks the tick, so weigh it against the no-stall rule. ItemComplexSpellCrystal takes the same path: check its Java too.
