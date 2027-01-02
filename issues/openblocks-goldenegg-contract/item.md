---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:egg-goldenegg-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: goldenegg: contract (writer A)

Write the contract file for goldenegg from the spec and the Java: block shape (not opaque, TESR only, no model), the icon texture egg, stack size 64, the recipe (9 cells ggg / geg / ggg, g = c:ingots/gold, e = minecraft:egg, 1 result), and a scenario per attribute of planning/mods/openblocks.features.json: placement owner, the stage table with its times and chances, the float and fall lengths, the setting egg/pickBlocks, the explosion. Done: the file is valid JSON and make contract-check MOD=openblocks OWNER=test-smith is clean for goldenegg.

Size: ~80k tokens.
Covers: goldenegg
Read first: spec goldenegg, goldenegg: stages
Java: BlockGoldenEgg:6-15, TileEntityGoldenEgg:171-287
Files: planning/mods/openblocks.contract/goldenegg.json

## Comments

### 2026-12-30T02:32:27Z · @test-smith

[test-smith] partial: goldenegg.json is written and passes both checks, but three known faults in its scenarios are not corrected yet (token budget).
Files: planning/mods/openblocks.contract/goldenegg.json
STATUS: partial. TESTS: 16 scenarios written, none played (no port). check_steps clean; contract-check only says 'in the contract, not in the port'. E2E: not run, as ordered.
LEFT TO DO, in target/fleet/scratch/openblocks-mini-me/gen.py, then rerun it and both checks:
1. RIDES and WALKS (does the mini me carry the player): `execute as @s on vehicle if entity ...` probably answers nothing when the player rides nothing, so WALKS would fail on a right port. Replace both by: ctl `tag @e[type=openblocks:mini_me] remove ridden` (expect '.'), ctl `execute as @s on vehicle run tag @s add ridden` (expect '.'), then `execute if entity @e[type=openblocks:mini_me,tag=ridden]` with 'Test passed' or 'Test failed|No entity was found'. They become lists, so S() must flatten its steps.
2. FLOOR counts only y -1. A block lifted from under the egg or a command block passes through it and lands on top (EntityBlock 82: it starts half a block up; 183-206: placed in its landing cell). Count y -1 to 3: [-2,-1,-2,17,3,17].
3. The stack-of-64 check matches any 64 in the inventory reply. Use `clear @s`, give 64, then `data get entity @s Inventory[0]` with expect 'count\\W+64(?![0-9])'.
Also the title of the chunk-unload scenario claims 1 in 390000; the honest figure is below 1 in 10000.
UNVERIFIED ASSUMPTIONS: repeating command blocks run in the test world; `scoreboard players get` answers 'has N'; min() takes three arguments; the settings and photo thresholds (min_changed, max_changed) are estimates.
NOT MEASURABLE: the exact 80 percent (36 eggs bound it to 18-35), brightness ramp, phantom copy and beam numbers, spin of the stages other than INERT and ROTATING_SLOW, the fall on a server stop (only the chunk unload is tested), the CarriedBlocks list on load, the creative tab.
Names not in openblocks.names.md: none needed for this file.

## Resolution

### 2026-12-30T02:34:56Z · @conductor

Finished by the conductor: the faults the report names are corrected, the files landed and merged.
