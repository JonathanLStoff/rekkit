---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-heal
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-heal-data']
closed: 2026-12-29
closed_by: conductor
---

# openblocks: Heal block: tile entity tick, regeneration in the cell above the block

Build src/simple/heal.rs and hooks/src/simple/heal.rs: not replaced by leaves, not flammable, creative only (no recipe); the tile entity ticks on the server (block_entity_tick, block_entity_ticks); the box is x..x+1, y..y+2, z..z+1 from the block's own cell; every 20 world ticks each non-creative player in it gets regeneration (1 tick, amplifier 10) and saturation (1 tick, amplifier 0). Done: contract-check clean; levels 1 and 3 pass.

Size: ~60k tokens.
Covers: heal
Read first: spec heal
Java: TileEntityHealBlock#func_145845_h
Files: mods/openblocks/src/simple/heal.rs, mods/openblocks/hooks/src/simple/heal.rs

## Comments

### 2026-12-30T03:12:40Z · @domain-builder

[domain-builder] partial: The healer is written and was built once, but healing has never been seen in the game: all 3 scenarios failed, each from a mistake in the scenario. Stopped by the token budget.
Files: mods/openblocks/src/simple/heal.rs, mods/openblocks/hooks/src/simple/heal.rs
FILES TO COPY for a block with a block entity: src/simple/heal.rs (rules and unit tests) and hooks/src/simple/heal.rs (block entity type, part, tick). They show the shape; the behaviour in the game is still unproven.

PLAYED: 0 of 3 passed (run name simpleheal).
1. 'heal block is placed by a player and does not burn': the block was placed and was still there after 200 ticks with fire on it, but the expected text openblocks:heal[^a-z] needs one more character and this block has no properties, so the reply ends at openblocks:heal.
2. and 3. 'a survivor in the box ...' and 'a creative player in the box ...': the `damage` step only measures. After it the trace shows instant_health and the player back in creative, so health was 20 before the healer could matter. These runs show nothing for or against the healer.

TESTS: cargo test passed; clippy on the domain crate printed nothing after heal.rs was written. contract-check was run through a filter that printed nothing for heal; I did not see its result, so run it again.

LEFT: play the scenarios once they are corrected; look at a drawn picture (none of the 3 takes one). The hooks crate does not compile at the moment because of simple/ladder.rs, see openblocks-jaded-ladder.

A PERSON JUDGES: the effect particles and icon shown for one tick each second.

### 2026-12-30T03:52:28Z · @domain-builder

[domain-builder] done: The healer works in the game: 1 health per 20 game ticks and food; two contract scenarios cannot pass as written
Files: mods/openblocks/src/simple/heal.rs, mods/openblocks/hooks/src/simple/heal.rs
Played: 1 of 3 passed. The other two fail by the scenario, not the code: they read health right after the hit, before the client knows it (hurt=20, then 10), and '== 5' counts on `wait 100` being 100 ticks (140 to 160 pass at the suite's 60 a second; 7 or 8 health gained). Proved with steps of my own (a temporary contract file, removed): frozen game, `tick step 100` gives exactly 5; a probe showed one health at 720, 740, 760...; food rises in the box and not outside it. The creative rule rests on the unit test and on the creative scenario, where health stayed at 10. Looked at: white with the red cross on every side, as heal.png. DEFERRED: nothing. TEST: cargo test 49 passed, clippy clean for the domain crate; make check-mods and contract-check OWNER=domain-builder clean.

## Resolution

### 2026-12-30T03:52:28Z · @conductor

The healer works in the game: 1 health per 20 game ticks and food; two contract scenarios cannot pass as written
