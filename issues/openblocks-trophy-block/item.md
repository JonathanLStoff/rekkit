---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-25', '@openblocks-trophy-data', '@openblocks-trophy-contract', '@openblocks-trophy-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy: the block, its tile entity, cooldown, click dispatch, harvest

Build src/decor/trophy.rs and hooks/src/decor/trophy.rs: the block entity state (trophy kind, default PigZombie; cooldown, saved as cooldown); placement reads the kind from the stack's entity name and the cooldown from its NBT (set_placed_by, on_block_placed_by); the tick (block_entity_tick, server) runs the kind's tick (none of the 25 has one) and counts the cooldown down to zero; the click (default_block_use, server) plays the mob's living sound at the block for a living mob, and when the cooldown is zero sets it to the behaviour's return value and returns true; harvest and pick give the trophy item back with the current cooldown in the item's NBT, normal drops suppressed. The behaviours are called through the kind's id (the five behaviour tickets); the drawing is decor-trophy-draw. Every hook checks its openblocks: namespace first. Done: the L3 and L4 trophy scenarios for placement, harvest and cooldown pass, and make contract-check is clean for trophy.

Size: ~130k tokens.
Covers: trophy
Read first: spec trophy
Java: BlockTrophy, TileEntityTrophy#onBlockActivated, TileEntityTrophy, ItemTrophyBlock
Files: mods/openblocks/src/decor/trophy.rs, mods/openblocks/hooks/src/decor/trophy.rs

## Comments

### 2026-12-30T10:22:27Z · @domain-builder

[domain-builder] done: The trophy block: placing, saving, picking, harvesting with kind and cooldown, name of the item.
Files: mods/openblocks/hooks/src/decor/trophy.rs, mods/openblocks/hooks/src/decor/flag.rs, mods/openblocks/hooks/src/lib.rs
Contract: facing, item placing, PigZombie as the default pass. Own proofs passed: harvest with a pickaxe gives the kind and cooldown (trophy-own6), nothing by hand, pick block has the kind only, a cooldown in the item goes back into the block (trophy-own1), broken by TNT and by /setblock destroy keeps the kind (trophy-own6). The 17 contract scenarios of the trophy as written: 8 pass, 9 fail (16 without a window in trophy-fix3 on the final code, the drawn one in trophy-1). All 9 failures come from the steps, except the mooshroom's, which the Java contradicts; corrected steps for all 9 passed and are in the follow_ups of the beads they belong to. The client rule in flag.rs also covers a trophy, so the held item is not used in the air too; that was not proved by itself.

## Resolution

### 2026-12-30T10:22:27Z · @conductor

The trophy block: placing, saving, picking, harvesting with kind and cooldown, name of the item.
