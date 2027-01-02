---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-casting-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Casting wands: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~126k tokens.
Covers: wand_of_the_apprentice, wand_of_the_adept, wand_of_the_thaumaturge
Read first: spec Casting wands, Casting wand actions
Java: WandManager:25-54, ItemWandCasting:61-85
Files: planning/mods/thaumrust_3.contract_b/wand_of_the_apprentice.json, planning/mods/thaumrust_3.contract_b/wand_of_the_adept.json, planning/mods/thaumrust_3.contract_b/wand_of_the_thaumaturge.json

## Comments

### 2026-12-27T23:56:02Z · @test-smith

[test-smith] done: Contract B for the three casting wands: 39 scenarios (23 apprentice, 8 adept, 8 thaumaturge), every outlined attribute covered at its level. None has been played in the game yet.
Files: planning/mods/thaumrust_3.contract_b/wand_of_the_apprentice.json, planning/mods/thaumrust_3.contract_b/wand_of_the_adept.json, planning/mods/thaumrust_3.contract_b/wand_of_the_thaumaturge.json
STATUS: done
TESTS: 39 contract scenarios added, not run live (the mod has no code yet), so none has been seen to fail or pass. cargo test: 1 passed (the mod's existing test, not mine). e2e-gen: nothing new.
E2E: dry-run pass, but it and contract-check do not read contract_b. I checked my files with my own script (target/fleet/tmp/check_casting_b.py): every attribute covered at its level, no unknown covers, ids all in the outline, every saved number saved before use, every step shape already used by another contract.
I did not open the other contract folder (thaumrust_3.contract/).

UNTESTED:
- Tooltip wording 'This wand currently holds N vis' (ItemWandCasting:57): I know no step that reads tooltip text. The scenario only compares photos at 0 and full vis; its screen region is copied from inrustrialcraft_2 unknown_seeds (made taller) and unproven for this slot. Needs a unit test for the text.
- Discount cap of 50 (WandManager:26): worn gear reaches only 10 in all, so the cap cannot be reached in play. Needs a unit test. Tested in play: 25 vis costs 24 at 5% and 23 at 10%, by Math.round.
- Sounds (wand, tool, zap), rarity, and not repairable: no scenario.
- A bore not turning to a blocked side: not here; contract_b/arcane_bore.json has a scenario named for it.
- Warded blocks, infernal furnace, crystal core and infusion altar are wand actions in the spec but not attributes of these items: no scenario.

COMMAND NEEDED: read a hovered item's tooltip text.
COMMAND NEEDED: a golem placer with a chosen core (its component name is not in the spec).

ASSUMPTIONS a live run must confirm:
- Vis is read from 'data get entity @s Inventory' as a key named vis, the original's NBT name.
- The golem scenarios set the core with 'data merge' on GolemType, the original's NBT name (EntityGolemBase:223). A port that saves it under another name fails at $k0, before the wand is used.
- node info is matched as the aspect name followed by its amount.
- The thaumaturge recharge test puts a fuller node far off, which feeds the near one at random, so its node bounds are wide (14 and 11).

## Resolution

### 2026-12-27T23:56:02Z · @conductor

Contract B for the three casting wands: 39 scenarios (23 apprentice, 8 adept, 8 thaumaturge), every outlined attribute covered at its level. None has been played in the game yet.
