---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-projector-block
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-projector-data', '@openblocks-projector-contract', '@openblocks-projector-contract-2', '@openblocks-empty-map-4', '@openblocks-map-data', '@openblocks-projector-mirrored']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Projector: half-height block, active bit, light, one slot, rotation, the block entity

The block: half-height box, not opaque, meta bit 0 is active, light 10 when active and litWhenDisplayingMap is on (conductor's answer: the setting off gives no light), right click opens the screen, breaking drops the slot's map. The block entity: one slot (stack limit 1) that takes only a height map or an empty map; a height map sets the id to its damage, an empty map is replaced by upgradeToMap, anything else sets -1; the active bit follows the id. Rotation 0..3 by rotate(delta), saved with the inventory (SyncedTileEntity saves the synced fields). On sync with an id and no record on this client, requestMapData. markMapDirty only with a world and an id of 0 or more (the original's || is fixed to &&). No tick. Done: the unit tests of the slot rules and rotation pass, the contract for projector is clean, and the block places, opens and keeps its map after a reload.

Size: ~140k tokens.
Covers: projector, projector_block_entity
Read first: spec projector (block), projector (tile entity)
Java: BlockProjector, TileEntityProjector#onInventoryChanged, TileEntityProjector#rotate, TileEntityProjector#onSync, TileEntityProjector#markMapDirty
Files: mods/openblocks/src/maps/projector.rs, mods/openblocks/hooks/src/maps/projector.rs

## Comments

### 2026-12-30T22:42:20Z · @domain-builder-pro

[domain-builder-pro] partial: INTERIM, work goes on: Slot, turn, light and a plain screen are written; not played yet.
Files: mods/openblocks/src/maps/projector.rs, mods/openblocks/src/maps/projector_screen.rs, mods/openblocks/hooks/src/maps/projector.rs, mods/openblocks/hooks/src/maps/projector_screen.rs, mods/openblocks/src/base/config.rs
INTERIM report, written while build 1 waits for the engine lock; it will be replaced. TEST: cargo test (filter maps) 64 passed; hooks cargo check passes. NOT DONE: clippy, any game run. The source still holds temporary checksum logging (lines marked ZZ in hooks/src/maps/data.rs and builder.rs) that must go before a commit.

## Resolution

### 2026-12-30T23:29:50Z · @conductor

mj1, mj3, mj4, mj7, qb1 (light with the setting on and off), qb3 (the screen refuses a stone and takes a map).
