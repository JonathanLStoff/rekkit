---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:be1-contract-furnace-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Infernal furnace: contract A

Write planning/mods/thaumrust_3.contract/<name>.json for infernal_furnace from the Java: shape, facing, face sprites, GUI size, slots and gauges, and one scenario per outlined attribute at its level, with the numbers of the named spec sections. Work alone: another agent writes the other copy, so do not read it. Done: every field and attribute of these blocks is covered and make contract-check lists nothing missing for them in this copy. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~130k tokens.
Covers: infernal_furnace
Read first: spec Infernal Furnace block entity
Java: TileArcaneFurnace:95-187, TileArcaneFurnace#ejectItem, BlockArcaneFurnace:28-97, BlockArcaneFurnace:198-293, BlockArcaneFurnace#restoreBlocks
Files: planning/mods/thaumrust_3.contract/infernal_furnace.json

## Comments

### 2026-12-28T01:00:34Z · @test-smith

[test-smith] done: Infernal furnace contract (copy A) written from the Java: all fields, 13 scenarios covering all 9 attributes, and the 3x3x3 multiblock. Static checks pass; nothing has been played live, the block is not in the port yet.
Files: planning/mods/thaumrust_3.contract/infernal_furnace.json
STATUS: done
TESTS: 13 scenarios + 1 multiblock (4 rotations, broken, incomplete) added; none played, the block is not in the port yet. cargo test passes (1 existing test).
E2E: dry-run pass; e2e-gen added nothing new.
contract-check: for the block only 'in the contract, not in the port' is left. The line "multiblock 'Infernal Furnace': 'build'" is also printed for the three other outline multiblocks and seems to come from the outline's own entries (first follow_up). test-gaps names nothing for infernal_furnace.
COMMAND NEEDED: none.
UNTESTED: fizz sound, smoke, sparkle and lava particle (no step reads them); quicksilver, tin, silver and lead bonuses and the excluded dusts (left to unit tests); the half-deep collision of the bars; textures of metas 1-10 (in the contract's notes, faces holds the default state only); the direction xp orbs leave in (only the points are checked; the direction is checked on the item).
WATCH ON THE FIRST LIVE RUN: (1) shape and faces describe meta 0, the heart, as the default state; if the port's default state is another part, that needs a decision. (2) The reload scenario reads the block entity's CookTime (the Java's NBT name) and needs the reload to end within one 80-tick round, at tick rate 10. (3) The multiblock's trigger is a list of steps: contract-check raised nothing on it, but no other contract has a trigger to compare with. (4) The limits on random nuggets are over 4 standard deviations wide. (5) The bonus scenario runs about 12,000 ticks at tick rate 200, a minute or more.
JAVA QUIRK: BlockArcaneFurnace:121 ends its inner loop early, so the heart does not notice losing the cell south of it or the one above that. Not asserted; the multiblock breaks a corner.
The other copy (contract_b) was not opened. target/fleet/progress/gen_infernal.py is the scratch script that wrote the JSON; the JSON is the source from now on.

## Resolution

### 2026-12-28T01:00:34Z · @conductor

Infernal furnace contract (copy A) written from the Java: all fields, 13 scenarios covering all 9 attributes, and the 3x3x3 multiblock. Static checks pass; nothing has been played live, the block is n
