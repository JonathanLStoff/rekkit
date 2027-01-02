---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-2-2
labels:
- key:block_entities-tests-forge-b
- mod:oxidized_shards
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Contracts (B): soul forge and its smelting

Write planning/mods/oxidized_shards.contract_b/soul_forge.json (shape, facing, faces, gui with size, title, 3 slots and the two gauges, scenarios) and soul_forge_smelting.json (scenarios). Every attribute of the two in the outline, those of the blocks part too, gets a scenario at its level. Expectations from the Java: 1600 ticks an essence, 200 a smelt, 12800 a diamond (test it with 8 essence, then with 7: no shard), the lighting tick cooks nothing. Stalls: input gone, output full (64 fragments), output blocked by another item, fuel gone: progress is 0 each time and fuel already lit burns on. Repeat: 8 iron ore on one essence give 24 fragments. Gauges at half: flame after 800 ticks, arrow after 100. Sides: every face reaches all three slots, in the order input, fuel, output; a hopper on top and one at a side fill the input first; one below takes the input first. Deepslate iron and gold ore smelt too (decided for the port). Done: both files valid, each outlined attribute covered.

Size: ~130k tokens.
Covers: soul_forge, soul_forge_smelting
Read first: spec 7. Recipes, Soul forge block entity, Soul forge GUI, Block faces, Soul forge block
Java: BlockSoulForge:15-182, ContainerSoulForge#b, TESoulForge#g
Files: planning/mods/oxidized_shards.contract_b/soul_forge.json, planning/mods/oxidized_shards.contract_b/soul_forge_smelting.json

## Comments

### 2026-12-28T16:10:54Z · @test-smith

[test-smith] done: Contract B for soul_forge (facts, 30 scenarios) and soul_forge_smelting (16 scenarios) written from the Java; every outlined attribute is covered at its level. No scenario has been played or compiled by the harness: the mod does not exist yet.
Files: planning/mods/oxidized_shards.contract_b/soul_forge.json, planning/mods/oxidized_shards.contract_b/soul_forge_smelting.json
STATUS: done
TESTS: 46 scenarios added, none run. `cargo test` cannot run: mods/oxidized_shards/Cargo.toml does not exist.
E2E: dry-run not possible: `make e2e-mod MOD=oxidized_shards DRY_RUN=1` stops at "no mod 'oxidized_shards' under mods/". `make e2e-gen` said 'nothing new'.
CHECKED: both files parse; an own script compared level + covers with the outline: none missing, none unknown. contract_check.py does not look at the steps while the port is missing (a copy with a nonsense step got the same answer), so the step syntax follows planning/harness.md and other contracts' examples but is not proven.
UNTESTED: nothing in the outline. Extraction is tested only from below, as a vanilla hopper cannot pull from a side; insertion is tested from all six (a dropper from below).
HOW: timed scenarios freeze the game and use `tick step`, so the counts are exact (200 ticks: nothing, 201: output; diamond 12800: nothing, 12801: shards). They fill slots with `item replace block ... container.0/1/2`, so the port's block entity must be a container with slots 0 input, 1 fuel, 2 output. The lit state is read as a block state property `lit=true|false`, a name chosen here, not in the Java. The diamond scenarios set tick rate 100 and set 20 again at the end.
PORT DECISIONS TESTED: deepslate iron and gold ore smelt; progress past a swapped input's time starts over (the Java keeps it and never finishes). Both are named in the spec or ticket.
INDEPENDENCE: I did not open <id>.contract/. I ran `make contract-compare` after writing the facts, and it printed that writer A has `active_faces` and uses `faces.side`, and that only A had a `repeat` proof under soul_forge. I then added one `repeat` scenario to soul_forge (3 iron ore give 9 fragments), so that addition was prompted by the comparison; its numbers are from the Java. I left the facts as they were.
COMPARE: the listed differences are A's `active_faces`, and `faces.side` in A against `back`/`left`/`right` in B, with the same sprite #17.

### 2026-12-28T16:10:54Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T16:37:05Z · @conductor

Contract B for soul_forge (facts, 30 scenarios) and soul_forge_smelting (16 scenarios) written from the Java; every outlined attribute is covered at its level. No scenario has been played or compiled
