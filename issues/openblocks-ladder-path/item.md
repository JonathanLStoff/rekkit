---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:simple-ladder-path-scaffolding-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: ladder / path / scaffolding: contract (writer A)

Write one contract file per name from the Java: shape, facing, face sprites, GUI slots (none here), sprite, stack size, durability, hardness, and a scenario per attribute of planning/mods/openblocks.features.json. Done: the files exist and make contract-check passes for each name.

Size: ~90k tokens.
Covers: ladder, path, scaffolding
Read first: spec ladder, path, scaffolding
Files: planning/mods/openblocks.contract/ladder.json, planning/mods/openblocks.contract/path.json, planning/mods/openblocks.contract/scaffolding.json

## Comments

### 2026-12-30T00:38:27Z · @test-smith

[test-smith] done: Contracts for ladder, path and scaffolding written from the Java (BlockLadder, BlockPath, BlockPathRenderer, BlockScaffolding, Config fuel handler). make contract-check MOD=openblocks reports no problem for these three names except the expected 'missing -> content-author' (no port yet). No scenario played, no code built.
Files: planning/mods/openblocks.contract/ladder.json, planning/mods/openblocks.contract/path.json, planning/mods/openblocks.contract/scaffolding.json
STATUS: done. TESTS: not applicable (contract files; the builder writes the Rust tests). E2E: not run (no code exists yet; contract-check only). UNTESTED: none without a scenario; but these covers are weak and flagged in follow_ups: scaffolding 'a face is not drawn against another scaffolding' (only a break and block census; culling is not observable by any step), scaffolding 'not climbable' (the player is outside the solid block, so the check cannot fail), ladder 'hardness 3.0, wood sound, not opaque, normal render' and path 'not opaque' (no step reads hardness, sound or opacity; recorded as contract fields and checked by the block-state expect only), ladder 'registered, placeable on a face, creative tab' (the creative tab is not observable by a step), path 'procedural render' and 'drawing' (only a photo with an unverified min_changed of 300). Java facts used: ladder open = metadata & 4, on top = metadata & 8, facing = metadata & 3 (0 = +z south, 1 = -z north, 2 = +x east, 3 = -x west); default state (meta 0) is closed on the bottom, shape [0,0,0,16,2,16]; collision and selection both from that shape; isLadder = metadata & 4; right click inherited from BlockTrapDoor. Ladder texture: openblocks/textures/blocks/ladder.png on all faces, taken from BlockTrapDoor's icon (its getTextureName gives openblocks:ladder); not read from the Java line itself, so the builder should confirm it. Ladder facing 'horizontal': the placement that turns it to the player is vanilla BlockTrapDoor, not in the mod's Java. Path: hardness and sound not set (OpenBlock default 1.0, stone); collision null; selection 0..0.1 (shape [0,0,0,16,1.6,16]); renderer seeds from (x ^ 31) * (y ^ 11) * z ^ i * 113 with Java precedence (* before ^), boxes width and length 0.1 to 0.4, top 0.02 to 0.07, drawn with the block's texture. Scaffolding: full cube shape, not opaque, hardness 0.1, random tick, fuel 100 ticks from the registered fuel handler (Config.java 638-646, item equals the scaffolding item), despawn rate default 4, rate 0 breaks on the first tick it is picked. Scenarios use the harness steps listed in planning/harness.md (settings, tick freeze, tick step, gamerule random_tick_speed, build layers, expect_blocks, expect_container, state position.N, key, tp, interact, break, photo). The scaffolding random-tick scenarios assume gamerule random_tick_speed is the snake_case name in this game; confirm when the harness first runs them. The spec and the Java agree on every number; no conflict to report. The folder openblocks.contract also holds other names written by other agents; I did not touch them.

## Resolution

### 2026-12-30T00:38:27Z · @conductor

Contracts for ladder, path and scaffolding written from the Java (BlockLadder, BlockPath, BlockPathRenderer, BlockScaffolding, Config fuel handler). make contract-check MOD=openblocks reports no probl
