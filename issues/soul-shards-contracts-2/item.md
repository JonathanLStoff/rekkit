---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:block_entities-tests-forge-a
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (A): soul forge and its smelting

Write planning/mods/oxidized_shards.contract/soul_forge.json (shape, facing, faces, gui with size, title, 3 slots and the two gauges, scenarios) and soul_forge_smelting.json (scenarios). Every attribute of the two in the outline, those of the blocks part too, gets a scenario at its level. Expectations from the Java: 1600 ticks an essence, 200 a smelt, 12800 a diamond (test it with 8 essence, then with 7: no shard), the lighting tick cooks nothing. Stalls: input gone, output full (64 fragments), output blocked by another item, fuel gone: progress is 0 each time and fuel already lit burns on. Repeat: 8 iron ore on one essence give 24 fragments. Gauges at half: flame after 800 ticks, arrow after 100. Sides: every face reaches all three slots, in the order input, fuel, output; a hopper on top and one at a side fill the input first; one below takes the input first. Deepslate iron and gold ore smelt too (decided for the port). Done: both files valid, each outlined attribute covered.

Size: ~130k tokens.
Covers: soul_forge, soul_forge_smelting
Read first: spec 7. Recipes, Soul forge block entity, Soul forge GUI, Block faces, Soul forge block
Java: BlockSoulForge:15-182, ContainerSoulForge#b, TESoulForge#g
Files: planning/mods/oxidized_shards.contract/soul_forge.json, planning/mods/oxidized_shards.contract/soul_forge_smelting.json

## Comments

### 2026-12-28T16:04:50Z · @test-smith

[test-smith] done: Contracts (A) written for soul_forge (21 scenarios, shape, facing, faces, gui, 2 gauges) and soul_forge_smelting (5 scenarios); every outlined attribute is covered at its level. None has been played: the port does not exist yet.
Files: planning/mods/oxidized_shards.contract/soul_forge.json, planning/mods/oxidized_shards.contract/soul_forge_smelting.json
STATUS: done
TESTS: 26 scenarios added, 0 played (no port to play them on). contract-check reports only 'soul_forge: in the contract, not in the port' for these two; test-gaps reports repeat, stall and gauge missing on 0 of 1. e2e-gen added nothing.
E2E: dry-run FAILS: 'no mod oxidized_shards under mods/'. cargo test FAILS: mods/oxidized_shards/Cargo.toml does not exist. Both are expected before the crate exists and must be run again once it does.
UNTESTED:
- Taking items out through the top and the four sides: vanilla has only the hopper below. Putting in is tested on all six faces (a dropper below).
- Stone bricks by shift-click: the spec says they are not moved in, but its rule is 'what a vanilla furnace smelts', and today's furnace smelts stone bricks. Left out, see follow-up.
- Contents dropped by an explosion: only hand, pickaxe and removal are tested.
- The glyphs from soul crystals: the harness cannot count particles.
ASSUMPTIONS a first live run must confirm: 'execute if items block' (which slot holds an item) has no precedent in the other contracts, and horizon/ is empty in this worktree, so I could not check that the engine has it; the blockstate property is called 'lit' (from the spec); long runs use 'tick freeze' + 'tick step' at tick rate 100 or 200. Half-full gauge photos ask for fill 0.5; the Java draws 8 of 14 (flame) and 13 of 24 (arrow).
PORT RULES tested that differ from the Java: progress above a swapped input's time restarts (spec), deepslate ores smelt (ticket).
I did not open or see oxidized_shards.contract_b.

### 2026-12-28T16:04:50Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T16:36:59Z · @conductor

Contracts (A) written for soul_forge (21 scenarios, shape, facing, faces, gui, 2 gauges) and soul_forge_smelting (5 scenarios); every outlined attribute is covered at its level. None has been played:
