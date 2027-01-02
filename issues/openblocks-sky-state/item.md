---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-sky
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-sky-data', '@openblocks-sky-contract', '@openblocks-sky-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sky: state, redstone flip, placement, recipes

Build src/decor/sky.rs and hooks/src/decor/sky.rs: the state with the powered bit (2) and the inverted bit (1); active = powered XOR inverted; the active block's selection box is empty and it has no model (the inactive one is the ordinary cube); the neighbour update (neighbor_changed, server) schedules a tick one tick later when the redstone signal (level_has_neighbor_signal) differs from the powered bit; the tick (tick_block) writes powered | inverted with flags 3; the inverted item's tooltip line (ItemSkyBlock.addInformation, its own lang key). The drawing of the active sky is decor-sky-draw, not this ticket. Every hook checks its openblocks: namespace first. Done: the L3 and L4 scenarios for sky pass (a signal flips it and the flip follows with one tick of delay) and make contract-check is clean for sky.

Size: ~90k tokens.
Covers: sky
Read first: spec sky
Java: BlockSky#func_149695_a, BlockSky#func_149674_a, BlockSky#func_149633_g, ItemSkyBlock#addInformation
Files: mods/openblocks/src/decor/sky.rs, mods/openblocks/hooks/src/decor/sky.rs

## Comments

### 2026-12-30T01:16:45Z · @conductor

The 'empty selection box' of an active block is only the outline the client draws (func_149633_g): cancel it with the block_highlight hook. The block stays a solid full cube that the crosshair hits and a player stands on (func_149668_a is not overridden). Never give it an empty shape.

### 2026-12-30T09:16:40Z · @domain-builder-pro

[domain-builder-pro] done: Sky block's state: inverted, powered by redstone after a tick, active, placement from the item's mark, tooltip.
Files: mods/openblocks/src/decor/sky.rs, mods/openblocks/hooks/src/decor/sky.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test (232 passed), cargo clippy, hooks test (19 passed) and clippy, check-mods: all pass at the end. IN GAME: 9 of the 11 contract scenarios passed in run decor3 (undrawn), the see-through one in decor2; the eleventh (tooltip) cannot pass as written, its corrected steps passed in decg3 (follow-up under openblocks-sky-data). DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-30T09:16:40Z · @conductor

Sky block's state: inverted, powered by redstone after a tick, active, placement from the item's mark, tooltip.
