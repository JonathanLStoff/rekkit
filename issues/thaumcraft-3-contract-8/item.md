---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-workers-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract B: Straw Golem, Tallow Golem, Iron Golem Guardian

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port. Place golems with their placer item, since a summoned one has no home.  An entity that shares its id with an item has _entity in its file name, so it does not overwrite the item's contract. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~126k tokens.
Covers: straw_golem, tallow_golem, iron_golem_guardian
Read first: spec Golem base entity, Straw golem entity, Tallow golem entity, Iron golem guardian entity
Java: EntityGolemWarrior#isValidTarget, EntityGolemWarrior#m, EntityGolemTallow#setup, AIHarvestCrop#c
Files: planning/mods/thaumrust_3.contract_b/straw_golem.json, planning/mods/thaumrust_3.contract_b/tallow_golem.json, planning/mods/thaumrust_3.contract_b/iron_golem_guardian_entity.json

## Comments

### 2026-12-28T00:13:32Z · @test-smith

[test-smith] done: Contract B written for straw_golem (5 scenarios), tallow_golem (6) and iron_golem_guardian entity (10); every outlined attribute has a scenario at its level. No scenario has been played: there is no port yet.
Files: planning/mods/thaumrust_3.contract_b/straw_golem.json, planning/mods/thaumrust_3.contract_b/tallow_golem.json, planning/mods/thaumrust_3.contract_b/iron_golem_guardian_entity.json
STATUS: done
TESTS: 21 scenarios added, 0 played live (no port code), so none has been seen to fail or pass. cargo test passes, but it holds 1 test and none of it is about these golems.
E2E: dry-run pass. I did not establish that the dry run reads contract_b, so it is no evidence for these files. A script checked the JSON against the outline: no attribute missing, none extra, levels equal. e2e-gen added nothing. contract-check on the mod was not run, because it reads the other writer's folder; only SCHEMA=1 was read.
The other contract folder was not opened. I read sibling files in contract_b for their step shapes.
UNTESTED:
- iron_golem_guardian 'never attacks its owner': the Players switch is clicked on and the owner stays unhurt, but nothing proves the switch took effect or that a stranger is attacked. That needs a second player. COMMAND NEEDED: a second (fake) player to be attacked.
- 'drops what it carries once' for straw and iron: in the Java neither picks anything up (AIHarvestCrop drops the crop on the ground; EntityGolemIronGuardian has no inventory). Their scenarios prove that nothing drops: no load, accessory, vanilla loot or experience.
- sounds, dart spread, the strength core's melee 6, the fence offset and the Fez healing rate are not covered here.
JAVA FACTS THE BUILDER NEEDS:
- The guardian's four switches show and work only with the intelligence core (GuiGolemIron:47, :95). Default is monsters only (EntityGolemWarrior#a: 1).
- The straw golem replants only with the intelligence core (AIHarvestCrop:83).
- The tallow golem empties every alembic round its crucible, not just its own (AIEmptyAlembic:83), 8 a phial, and needs phials or a bucket in its slot.
ASSUMPTIONS TO CHECK ON THE FIRST LIVE RUN: core is custom_data {core:N} on the placer, as in the sibling contracts; the use step's face takes north and west; block replies match age[^0-9]+N; the husk across the gap is hit within 600 ticks; crops are found within 1000 ticks (the Java searches at random).

## Resolution

### 2026-12-28T00:13:32Z · @conductor

Contract B written for straw_golem (5 scenarios), tallow_golem (6) and iron_golem_guardian entity (10); every outlined attribute has a scenario at its level. No scenario has been played: there is no p
