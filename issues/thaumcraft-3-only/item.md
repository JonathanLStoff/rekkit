---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: only the tile-entity part of the infusion altar and infernal furnace should stop a piston

BlockInfusionWorkbench:87 gives a tile entity to metadata 1 only and BlockArcaneFurnace:317 to metadata 0 only, so a 1.4.7 piston could push the other parts. push_reaction in the block JSON is per block, so every part is now IMMOVEABLE. The engine resolves reactions per state (horizon-world level/piston_reactions.rs, resolve_piston_reactions); a native answer there could free the other parts. Not checked: whether mods can reach that hook, and that our `part` values equal the original metadata.

## Resolution

### 2026-12-28T22:55:57Z · @conductor

Taken into the contract, or noted.
