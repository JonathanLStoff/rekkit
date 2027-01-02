---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:entities-flying-block
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts', '@gravity-gun-contracts-2', '@gravity-gun-hook']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: The block in flight: take, fall, land, save

flying_block.rs: declare gravrust_gun:block, its part state and the synced block state attachment; take_block(host, level, pos) returning the entity, all or nothing; the tick (move, gravity unless held, the landing check in the three modes, drag); setting down with state and block entity data, or dropping the item and spilling the contents (a chest with a LootTable and no Items rolls it with level_roll_loot first); set_age for the distance pull, which keeps it at -2. Export the read of the block state for the client: the renderer is a ticket of the `blocks` part. lang: `entity.gravrust_gun.block`. The block entity must leave the world once and arrive once: no path may leave two copies or none. Done: builds; unit tests for the tick's numbers and the landing choice; the block scenarios pass once entities-pick-up and the keys are in.

Size: ~190k tokens.
Covers: block
Read first: spec Block in flight entity, Block in flight on Horizon
Java: EntityBlock#j_, EntityBlock#handleIInventoryBreak
Files: mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/content/assets/gravrust_gun/lang/en_us.json

## Comments

### 2026-12-28T17:35:20Z · @hook-engineer

[hook-engineer] done: gravrust_gun:block is declared, moves, falls, lands in the three modes, places itself with state and block entity data or drops and spills. Builds, clippy clean, 12 unit tests. Not run in the game: nothing calls take_block yet.
Files: mods/gravrust_gun/hooks/src/flying_block.rs, mods/gravrust_gun/content/assets/gravrust_gun/lang/en_us.json
STATUS: done
HOOKS:
- register: declare_general_entity(block, 0.925, saved, 10 chunks, every 5 ticks), pickable, collidable, entity part with state.
- EntityPart::general_entity_tick -> age, displace, gravity unless held, landing check, drag, set down or drop and spill.
FOR OTHER TICKETS (flying_block.rs): take_block(host, level, pos) -> Option<EntityRef>; set_age(host, entity, PULLED_AGE); is_flying_block(host, entity); KIND; client: carried_state(&dyn ClientHost, entity) -> Option<Compound> with Name and Properties, None until synced (static BLOCK_STATE).
CHOICES:
- The engine leaves velocity alone on a collision, so the tick zeroes the stopped axes itself, as the original's move did.
- Spilled stacks start 0.1 to 0.9 from the entity's middle, as EntityBlock.java:160 has it (this.t + var10), not from the cell's corner as the spec's 'into the cell' reads.
- Replaceable is asked of the block state (BlockState.canBeReplaced), not of the tag.
- If the block set down refuses its data, the contents spill instead of being lost.
- take_block puts the block back when another mod refuses the entity, but it can only see that when it is not called inside another open transaction.
NOT PROVEN: no scenario was played; take_block, the tick's host calls, saving and the client sync are only compiled. The unit tests cover the numbers, the landing choice, lots, state changes, reading saved items and the codec.
GAPS: the horizon follow_up on the loot seed.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks clippy -D warnings pass.

## Resolution

### 2026-12-28T17:35:21Z · @conductor

gravrust_gun:block is declared, moves, falls, lands in the three modes, places itself with state and block entity data or drops and spills. Builds, clippy clean, 12 unit tests. Not run in the game: not
