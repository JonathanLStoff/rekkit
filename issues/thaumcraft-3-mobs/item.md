---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:lk-contract-mobs-wands-gear-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Mobs, wands and gear: contract A

Write planning/mods/thaumrust_3.contract/<id>.json for the features mobs, wands, gear from the Java: for every attribute the outline gives them at least one scenario at its level that names it in covers. The blocks, items and entities themselves have their own contract files: test only what the feature adds. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~140k tokens.
Covers: mobs, wands, gear
Read first: spec Mobs and spawns, Casting wands, Casting wand actions, Repair by vis
Java: Config#initEntitySpawns, WandManager:13-88, ItemWandCasting:61-85, EventHandler:194-241
Files: planning/mods/thaumrust_3.contract/mobs.json, planning/mods/thaumrust_3.contract/wands.json, planning/mods/thaumrust_3.contract/gear.json

## Comments

### 2026-12-28T01:43:39Z · @test-smith

[test-smith] done: Contract files for mobs, wands and gear written: 7 scenarios covering 4 of the 5 attributes. The config switch attribute has no scenario, because no agreed command changes the config.
Files: planning/mods/thaumrust_3.contract/mobs.json, planning/mods/thaumrust_3.contract/wands.json, planning/mods/thaumrust_3.contract/gear.json
STATUS: done, with one attribute left without a scenario as the ticket prescribes.
TESTS: 7 scenarios added (mobs 2, wands 3, gear 2), none played in game yet: the mod is not built. cargo test passes, but it has only 1 test and does not exercise these files.
E2E: dry-run pass; e2e-gen added nothing new. contract-check SCHEMA=1 only prints the format, it validates nothing. A full contract-check, filtered to these three features and their attribute texts, printed no line about them, and so did not flag the uncovered config attribute either.
COMMAND NEEDED: switch spawn_angry_zombies and spawn_fire_bats off for a test.
UNTESTED: (1) 'a config switch turns each of the two spawns off': no command or step changes the config. (2) The 50% cap in 'worn discounts add up to 50% at most': the four discount pieces give 10% together, so play proves only the sum; the scenarios that cover this attribute do not prove the cap. (3) Spawn weights 6 and 10 and groups of 1: too fine to measure in play, given in facts.
RISKS: natural spawning is random. The plains scenario runs 30 rounds of 600 sprinted ticks; by my rough estimate it misses an Angry Zombie well under 1 time in 100. It is also the slowest scenario. The Nether is its biome painted with fillbiome in the overworld, not the dimension.
The other contract folder was not opened. I did read files in our own folder (angry_zombie, firebat, axe_of_the_stream, arcane_worktable, wand_of_the_apprentice, config) for step conventions.
Generator script: target/fleet/scratch/mobs_contract.py (scratch, not to be committed).

## Resolution

### 2026-12-28T01:43:39Z · @conductor

Contract files for mobs, wands and gear written: 7 scenarios covering 4 of the 5 attributes. The config switch attribute has no scenario, because no agreed command changes the config.
