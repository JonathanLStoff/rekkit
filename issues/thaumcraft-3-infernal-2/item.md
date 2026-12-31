---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-furnace-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Infernal furnace: contract B

Write planning/mods/thaumrust_3.contract_b/<name>.json for infernal_furnace from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~130k tokens.
Covers: infernal_furnace
Read first: spec Infernal Furnace block entity
Java: TileArcaneFurnace:95-187, TileArcaneFurnace#ejectItem, BlockArcaneFurnace:28-97, BlockArcaneFurnace:198-293, BlockArcaneFurnace#restoreBlocks
Files: planning/mods/thaumrust_3.contract_b/infernal_furnace.json

## Comments

### 2026-12-28T01:03:56Z · @test-smith

[test-smith] done: Contract B of the infernal furnace written from the Java: facts, all shell sprites, one multiblock and 24 scenarios covering all 9 attributes at their levels. Not yet played: there is no port to play it against.
Files: planning/mods/thaumrust_3.contract_b/infernal_furnace.json
STATUS: done
TESTS: 24 scenarios and 1 multiblock added, none run in game, so none has been seen to fail or pass; cargo test passes (existing tests only)
E2E: dry-run pass. Its step count is 43825 both before and after this file was added, so it does not appear to read contract_b. contract-check OWNER=test-smith said 'matches' before the file existed too, so neither proves this copy. I checked it with my own script instead: every outlined attribute has a scenario at its level, every step kind is a documented one, every ctl command expands with balanced brackets.
CONTRACT-CHECK (whole mod, no owner) prints one infernal line, about contract A or the outline: planning/mods/thaumrust_3.contract/multiblock 'Infernal Furnace': 'build'. I saw only that line of the other copy and did not open it.
UNTESTED: (1) the 1 in 15 + 5 x bellows chance of 1 Fire or Evil flux per smelt: too rare for a reliable scenario, needs a unit test. (2) The bonus exclusion list (dusts as input): the port has no such items, unit test. (3) Light 13, fizz and lava-pop sounds, smoke and lava particles. (4) Shell and grate sprites: the contract's faces hold only one state, so I gave the default state (meta 0, lava) and wrote the full table for metas 1-10 in notes; no check compares it. (5) The south middle cell and the one above it are not looked at by the neighbour check as decompiled (BlockArcaneFurnace:121); left out because the decompiler may have misread the loop.
CHOICES THE OTHER COPY MAY MAKE DIFFERENTLY: shape [0,0,0,16,4,16] is the selection box and collision of meta 0; its ray-trace bounds are 0. The real period is 81 - 20 x bellows ticks, one more than the spec's (TileArcaneFurnace:109-140), and the counts allow for it. Two counts allow 1 vis for the port's own node regeneration (1 per 1200 ticks). The no-bellows nugget scenario waits 2660 ticks and fails by chance about once in 10,000 runs.
The generator and checker I used are target/fleet/progress/gen_infernal_b.py and check_infernal_b.py.
COMMAND NEEDED: none

### 2026-12-28T01:03:57Z · @conductor

Report filed, status not changed to done: For more information, try '--help'.. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T01:04:07Z · @conductor

Contract B of the infernal furnace written from the Java: facts, all shell sprites, one multiblock and 24 scenarios covering all 9 attributes at their levels. Not yet played: there is no port to play
