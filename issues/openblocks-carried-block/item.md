---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:crane-carried-block
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-crane-control-3', '@openblocks-magnet-whitelists']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Carried block: take out, save, put down, drop (no loss, no copy)

The entity that carries one block with its contents, registered as entity id 704 (registry name MountedBlock), also used by the golden egg. src/crane/carried.rs: the pure rules (the put-down order: the block's cell, then up, north, south, west, east, down; the drop; the once-only release flag). hooks/src/crane/carried.rs: take out (read the block state and the block entity's data, remove the block with no side effects so no contents drop, spawn the entity; a failed spawn puts the block back), save and load (state and data with the chunk, no link, on load placed by its own tick or dropped), put down (the first air cell; the state fitted to its neighbours with level_update_from_neighbour_shapes; the stored data restored; a cell without a block entity to read is a guard, not a crash), drop (the item and the stored contents, once), damage from any source (drop, then removed, no hurt), void below -500. Never placed while riding. The spawn payload carries the state id (add_payload). Done: cargo test with item counts before, during and after a take-out, a save and load, and a put-down with a full chest where nothing is free (every stack kept, none doubled); contract-check clean for mounted_block; levels 1, 3 and 4 pass.

Size: ~170k tokens.
Covers: mounted_block
Read first: spec mounted_block (entity `EntityMountedBlock`, id 704), Ends: what happens to a carried thing
Java: EntityMountedBlock#tryPlaceBlock, EntityMountedBlock#dropBlock, EntityBlock#create
Files: mods/openblocks/src/crane/carried.rs, mods/openblocks/hooks/src/crane/carried.rs

## Comments

### 2026-12-31T01:15:49Z · @domain-builder-pro

[domain-builder-pro] partial: The carried block with its contents is written; not played yet
Files: mods/openblocks/src/crane/carried.rs, mods/openblocks/hooks/src/crane/carried.rs, mods/openblocks/hooks/src/lib.rs
INTERIM. TEST: unit tests of the crane domain modules pass (cargo test crane: 18 passed, before two small later edits of magnet.rs and backpack.rs); clippy with -D warnings is clean for the domain and the hooks crate. NOT PROVEN IN THE GAME: the first native build is still waiting for the lock and no scenario has been played. Trial scenarios are in planning/mods/openblocks.contract/zz_crane.json, none seen passing yet.

### 2026-12-31T01:59:52Z · @domain-builder-pro

[domain-builder-pro] partial: A lifted block keeps its state and contents and comes back exactly once in every end played; the removal below y -500 and a real crash between saves are not proven
Files: mods/openblocks/src/crane/carried.rs, mods/openblocks/hooks/src/crane/carried.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial. PASSED in run cr4: registered and made by the pick; no item and no copy when a chest is lifted; relog keeps 3 apples; furnace keeps facing east; stone put down in its own cell; backpack off; let go by click; no free cell drops chest and apples once; half a double chest; player 1000 blocks away and back; to the nether and back; another backpack; stone after a relog. Run cr5: a full chest carried 40 up and 20 along holds apples and sword at every step; hit by a player; /kill; blown up; death and logout with a full chest; stone after a death; the magnet killed (the chest then drops itself and its contents). Run cr6: burning furnace, jukebox, two quick clicks. CHANGED EXPECTATION: contracts expect a released block in cell [0,1,0]; it lands in [0,0,0], since the magnet grows by its load and hangs lower (EntityMagnet.java 78-117, target 271-273). NOT PROVEN: 'dd fix a mounted block moved below y -500 ...' FAILED in cr2 (a summoned block does not take its state from the command) and has no working version; it must be called unproven. Fire, lava and cactus touching the block, unseen loot, a crash between two saves. The draw data is not checked. FOR OTHERS: carried::take(host, level, pos, at, player) -> Option<EntityRef>, then hold, move_to (may return a new entity), tell (for the clients), let_go, put_down, hit; SEEN on the entity has its state, place now and a tick before.

### 2026-12-31T01:59:53Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-31T02:02:18Z · @conductor

Committed; compared with EntityBlock and EntityMountedBlock; 16 scenarios passed (crx2, crx3, crx7, crx10). Fire, lava, cactus, unseen loot and saving with nobody there go with openblocks-crane-ends.
