---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:maps-cartographer-drawing
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-cartographer-items', '@openblocks-cartographer-mapping', '@openblocks-asset-map']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Cartographer drawing: body, base, eye, mapping view, label and selection

The client drawing with block_entity_submit or an entity draw: ModelCartographer (openblocks:textures/models/cartographer.png, 32 x 32; body cube 5 x 2 x 5 px, base 3 x 1 x 3 turning by eyeYaw, two arms 1 x 4 x 1 px), the ender eye as a flat 0.1875 quad that moves 1/50 of the difference to a random target each frame (client only). While mapping: a 64 x 64 texture, one cell per chunk (row x size + column), green 0xFF00FF19 mapped and dark green 0xFF00600B not, drawn as a 0.16 quad. Not mapping: a 0.25 quad (uv 0 to 0.5) and the centre text x,z scaled to 12 of 16 units, at most 0.5. The selection overlay when the player looks at it: 9 frames of 10 (random skip), a 0.09 square and a cyan cone (alpha 0.125) to a 0.25 square. Done: the drawing matches the list in the game and the eye moves.

Size: ~110k tokens.
Covers: cartographer_drawing
Read first: spec Mapping (`EntityCartographer.MapJobs`, `isMapping`), cartographer (entity)
Java: EntityCartographerRenderer, ModelCartographer, EntityCartographerRenderer.Selection
Files: mods/openblocks/src/maps/cartographer_draw.rs, mods/openblocks/hooks/src/maps/cartographer_draw.rs

## Comments

### 2026-12-30T22:42:03Z · @domain-builder

[domain-builder] partial: INTERIM, work goes on: The drawing is written; no picture was looked at yet.
Files: mods/openblocks/src/maps/cartographer_draw.rs, mods/openblocks/hooks/src/maps/cartographer_draw.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/content/assets/minecraft/atlases/blocks.json
INTERIM report, written while build 1 waits for the engine lock; it will be replaced. TEST: cargo test (filter maps) 64 passed; hooks cargo check passes. NOT DONE: clippy, any game run. The source still holds temporary checksum logging (lines marked ZZ in hooks/src/maps/data.rs and builder.rs) that must go before a commit.

## Resolution

### 2026-12-30T23:29:49Z · @conductor

Runs mj3, mj5, mj6; the pictures of body, eye, beam, coordinates and chunks looked at by the lead too.
