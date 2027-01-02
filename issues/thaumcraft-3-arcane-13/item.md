---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be2-contract-devices-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Arcane levitator and ear: contract A

Write the contract file of each covered block from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~130k tokens.
Covers: arcane_levitator, arcane_ear
Read first: spec Arcane Levitator block entity, Arcane Ear block entity
Java: TileLifter:19-88, BlockLifterRenderer:44-90, TileSensor:34-60, BlockWoodenDevice:47-81, BlockWoodenDevice:517-539
Files: planning/mods/thaumrust_3.contract/arcane_levitator.json, planning/mods/thaumrust_3.contract/arcane_ear.json

## Comments

### 2026-12-27T23:25:40Z · @test-smith

[test-smith] done: Contract copy A of arcane_levitator (7 scenarios) and arcane_ear (7 scenarios), written from the Java; every outlined attribute is covered. None has been played in game yet: the blocks do not exist.
Files: planning/mods/thaumrust_3.contract/arcane_levitator.json, planning/mods/thaumrust_3.contract/arcane_ear.json
STATUS: done
TESTS: 14 scenarios added, none run in game (no port yet, so none has been seen to pass or fail); cargo test passes (existing tests only)
E2E: dry-run pass; e2e-gen added nothing
CONTRACT-CHECK: for both blocks only 'in the contract, not in the port' is left.
UNTESTED: sounds, sparkles and the levitator's inner glow (looks only); boats (a minecart is tested); the ear's top sprite while powered, ss_core.png#60 (BlockWoodenDevice#a with cl 59; faces hold the idle block, #44); the ear's drawn shape, a base with a post and four horns (BlockWoodenDeviceRenderer:77-106), while its outline is a full cube.
BOUNDS TO WATCH at the first live run: the levitator heights come from a simulation of TileLifter#g with today's pig and minecart gravity and drag. The pig bobs 9.13-10.16 blocks above its start for range 10 and up to 9.21 for range 9, so the scenarios take the highest of nine looks (>= 9.3).
The ear's 10 ticks are counted by a repeating command block and a scoreboard: the test world must allow command blocks, else the count is 0 and the scenario fails.
The vis scenario uses the commands `thaumrust_3 node clear|add|level`, as arcane_bore.json does.
The contract_b folder was not opened.

## Resolution

### 2026-12-27T23:25:41Z · @conductor

Contract copy A of arcane_levitator (7 scenarios) and arcane_ear (7 scenarios), written from the Java; every outlined attribute is covered. None has been played in game yet: the blocks do not exist.
