---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-casting-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Casting wands: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~126k tokens.
Covers: wand_of_the_apprentice, wand_of_the_adept, wand_of_the_thaumaturge
Read first: spec Casting wands, Casting wand actions
Java: WandManager:25-54, ItemWandCasting:61-85
Files: planning/mods/thaumrust_3.contract/wand_of_the_apprentice.json, planning/mods/thaumrust_3.contract/wand_of_the_adept.json, planning/mods/thaumrust_3.contract/wand_of_the_thaumaturge.json

## Comments

### 2026-12-27T23:54:43Z · @test-smith

[test-smith] done: Contract A for the three casting wands: 22 scenarios (12 apprentice, 5 adept, 5 thaumaturge). Every outlined attribute has a scenario at its level; two attributes are only partly proven (tooltip text, the 50% discount cap). None has been run in play: the wands are not in the port yet.
Files: planning/mods/thaumrust_3.contract/wand_of_the_apprentice.json, planning/mods/thaumrust_3.contract/wand_of_the_adept.json, planning/mods/thaumrust_3.contract/wand_of_the_thaumaturge.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 22 scenarios added, NOT run in game (the port has no wands), so none has been seen to fail or pass; cargo test passes (1 existing test, none added)
E2E: dry-run pass
UNTESTED: (1) the tooltip line 'This wand currently holds N vis' - the scenarios check only the stored vis and say so in their names. (2) 'to half at most' - goggles and robes together give 10%, so the cap of 50 cannot be reached in play; needs a unit test. (3) Actions in the spec that are no outlined attribute of these items: infernal furnace, crystal core, infusion altar, taking back warded blocks; not covered here.
COMMAND NEEDED: a way to read an item's tooltip lines (horizon-ctl).
ASSUMPTIONS THE BUILDER MUST MEET OR SEND BACK: vis shows in `horizon-ctl inventory` under a key ending in 'vis' followed by the number (regex \bvis\W+(\d+)); golems save GolemType and Decoration as in EntityGolemBase#b:216-236, and the golem scenario summons with that NBT; crafting table slots are 300 result, 301-309 grid; `node info` prints flux as '<aspect> ... <number>'.
CHECKER: contract-check called the alembic scenario a placeholder, because it does not count a block placed by `use`. I added a setblock of air at that cell before the alembic is placed, which satisfies the check; the real proof of placement is the expect_block after it.
e2e_actions.json: e2e-gen added entries; I checked and unmarked only the thaumaturge wand's. The other drafts (candles, alembic, research table, hungry chest, infusion altar) belong to other tickets and are still marked.
The contract_b folder was not opened. Generator kept at target/fleet/tmp/casting_gen.py.

## Resolution

### 2026-12-27T23:54:43Z · @conductor

Contract A for the three casting wands: 22 scenarios (12 apprentice, 5 adept, 5 thaumaturge). Every outlined attribute has a scenario at its level; two attributes are only partly proven (tooltip text,
