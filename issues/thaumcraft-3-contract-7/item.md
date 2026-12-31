---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-workers-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract A: Straw Golem, Tallow Golem, Iron Golem Guardian

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port. Place golems with their placer item, since a summoned one has no home.  An entity that shares its id with an item has _entity in its file name, so it does not overwrite the item's contract. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~126k tokens.
Covers: straw_golem, tallow_golem, iron_golem_guardian
Read first: spec Golem base entity, Straw golem entity, Tallow golem entity, Iron golem guardian entity
Java: EntityGolemWarrior#isValidTarget, EntityGolemWarrior#m, EntityGolemTallow#setup, AIHarvestCrop#c
Files: planning/mods/thaumrust_3.contract/straw_golem.json, planning/mods/thaumrust_3.contract/tallow_golem.json, planning/mods/thaumrust_3.contract/iron_golem_guardian_entity.json

## Comments

### 2026-12-28T00:10:05Z · @test-smith

[test-smith] done: Contracts for the Straw Golem, Tallow Golem and Iron Golem Guardian entities: 18 scenarios, every outlined entity attribute covered at its level. None has been played: the port has no golems yet.
Files: planning/mods/thaumrust_3.contract/straw_golem.json, planning/mods/thaumrust_3.contract/tallow_golem.json, planning/mods/thaumrust_3.contract/iron_golem_guardian_entity.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 18 scenarios added (straw 4, tallow 6, guardian 8), not run in game. cargo test passes, but it only runs the mod's 1 existing test and touches none of this.
E2E: dry-run pass (it checks the format and builds the plan, it does not play the scenarios).
UNTESTED: outside the outline's attributes and not covered: vis healing (100 ticks on the guardian, halved by the Fez), the strength core's melee of 6, the perception core's ranges, the cookie, sounds.

Contract check: `make contract-check SCHEMA=1` only prints the format, it validates nothing. A full `make contract-check MOD=thaumrust_3` still exits 1 for the mod. For this ticket's ids it lists only iron_golem_guardian: not in the port yet, and the four L2 attributes of the ITEM of that id, which belong in iron_golem_guardian.json, not here. Coverage was compared with features.json by a small script.

COMMAND NEEDED: a placer item carrying a core (the spec names no component for it). Until then every golem is placed with its placer, and `data merge entity` then sets the original's saved keys: GolemType, ItemCarried, Owner. The scenarios also read GolemType, Targets and TallowType. wand_of_the_apprentice.json already uses GolemType and Decoration that way. The builder must save and load these keys under these names; Owner is a player name, as in EntityGolemBase#b(bq):216-236. If the port saves the owner as a UUID, the last three steps of the owner scenario (the control that a non-owner is attacked) come back to me.

Choices to know when a scenario fails: the straw golem finds crops at random (AIGotoGrownCrops:69-90), so its harvest waits 2400 ticks and an exact copy of the original's odds could rarely miss a crop. Neither the straw golem nor the guardian carries anything by itself, so their drop scenarios give them a stack through ItemCarried. Straw health with a Top Hat is 13 (EntityGolemStraw#aT:51-53).

`make e2e-gen` added 3 stage_3_interactions to e2e_actions.json. The draft entries I saw there are tallow candles and an alembic, not golems; I did not check them or remove any mark.

I did not open contract_b. I read parts of golem_dart.json, crucible_alchemy.json and wand_of_the_apprentice.json in contract A for step conventions. Helper scripts left in target/fleet: tc3c7_gen.py (writes the three files), tc3c7_outline.py, tc3c7_verify.py.

## Resolution

### 2026-12-28T00:10:05Z · @conductor

Contracts for the Straw Golem, Tallow Golem and Iron Golem Guardian entities: 18 scenarios, every outlined entity attribute covered at its level. None has been played: the port has no golems yet.
