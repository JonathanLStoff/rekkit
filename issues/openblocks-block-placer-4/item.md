---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-block_placer
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-block-placer-3', '@openblocks-block-placer', '@openblocks-block-placer-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Block Placer: redstone edge, use item on block

Block Placer behaviour: the rising edge from neighbor_changed (server) with a non-empty inventory places the first non-empty slot's item at the target cell (the cell its facing points to, unless a non-replaceable solid is there); the use is level_use_item_on_block as a survival player beside the target face, in the order of OpenModsFakePlayer#tryPlaceItem; the returned stack replaces the slot (buckets empty, block items shrink). The 9-slot inventory and its menu come from the screen ticket. Done: make contract-check is clean for block_placer and its level 1, 3 and 4 scenarios pass.

Size: ~110k tokens.
Covers: block_placer, world_fake_player_actions
Read first: spec block_placer
Java: TileEntityBlockPlacer#placeBlock, TileEntityBlockPlacer$1#usePlayer, BlockBlockPlacer#func_149651_a
Files: mods/openblocks/src/world/block_placer.rs, mods/openblocks/hooks/src/world/block_placer.rs

## Comments

### 2026-12-30T09:27:06Z · @domain-builder

[domain-builder] done: Block Placer works: each rising edge uses the first full slot on the cell before it, as a survival player who looks back at the placer.
Files: mods/openblocks/src/world/block_placer.rs, mods/openblocks/src/world/six_ways.rs, mods/openblocks/hooks/src/world/block_placer.rs, mods/openblocks/hooks/src/world/acts.rs
TEST: cargo test (domain crate) 232 + 1 passed, clippy clean; make hooks-cargo clippy -D warnings clean. Played: 10 scenarios pass as written (run wpl1; the reload one again in wfi2). The water bucket one fails by the Java and passes corrected (run wlast1). Also proven: a furnace looks away from the placer, a log lies along it (wlast1), facing up with a chest and with our own block (wdr1), placed under a ceiling it faces down (wfi2), a broken placer drops all its stacks (wsc2). The stack is out of its slot while it is used, so nothing can be there twice. The original goes on and loads a target that is not loaded; the port does nothing then. Not proven: an item use cancelled by another mod.

## Resolution

### 2026-12-30T09:27:07Z · @conductor

Block Placer works: each rising edge uses the first full slot on the cell before it, as a survival player who looks back at the placer.
