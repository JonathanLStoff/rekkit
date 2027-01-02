---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-carriers-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract A: Wood Golem, Clay Golem, Advanced Clay Golem, Stone Golem, Advanced Stone Golem

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port. Place golems with their placer item, since a summoned one has no home.  Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem
Read first: spec Golem base entity, Wood golem entity, Clay golem entity, Advanced clay golem entity, Stone golem entity, Advanced stone golem entity
Java: EntityGolemBase#customInteraction, ItemGolemPlacer#spawnCreature
Files: planning/mods/thaumrust_3.contract/wood_golem.json, planning/mods/thaumrust_3.contract/clay_golem.json, planning/mods/thaumrust_3.contract/advanced_clay_golem.json, planning/mods/thaumrust_3.contract/stone_golem.json, planning/mods/thaumrust_3.contract/advanced_stone_golem.json

## Comments

### 2026-12-28T00:07:28Z · @test-smith

[test-smith] done: Contract A for the five worker golems: 25 scenarios covering every outlined attribute; format and dry run pass, none played yet.
Files: planning/mods/thaumrust_3.contract/wood_golem.json, planning/mods/thaumrust_3.contract/clay_golem.json, planning/mods/thaumrust_3.contract/advanced_clay_golem.json, planning/mods/thaumrust_3.contract/stone_golem.json, planning/mods/thaumrust_3.contract/advanced_stone_golem.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 25 scenarios added in 5 contract files, one or more per outlined attribute at its level. None has been played: the port does not exist yet, so none has been seen to fail or pass.
CHECKS: cargo test passes (1 test, not from this ticket). make contract-check SCHEMA=1 only prints the format, so make contract-check MOD=thaumrust_3 VERBOSE=1 was run too: it reports nothing for these five entities (its 703 other problems are other tickets').
E2E: dry-run pass (17802 steps), run before the draft marks of the five golem placers in e2e_actions.json were removed. Other drafts there (candles, alembic, sided neighbours) are other tickets' and unchecked.
UNTESTED: Bowtie and Spectacles strength (their own items' contracts); step sounds; creeper avoidance.
COMMAND NEEDED: none.
NOT READ: a hook refused EntityGolemClay#getMissingItems, EntityGolemBase#setup and ItemGolemPlacer#onItemUseFirst as already read, though they never printed. The spec was used for them, and EntityGolemClayAdvanced#getMissingItems for the clay golem's count. Whoever compares the contracts should check 'clay golem stops at 20' against EntityGolemClay#getMissingItems.
ASSUMED OF THE PORT: entity data keeps the original's names (GolemType, Decoration as letters, Health). Cores are set by /data merge GolemType on a placed golem, because the spec does not name the placer's core component. Golem slots are menu ids 300 and up, slot order as in the Java container.
The files were written by target/fleet/tmp/golems_a.py. The other contract folder was not opened.

## Resolution

### 2026-12-28T00:07:28Z · @conductor

Contract A for the five worker golems: 25 scenarios covering every outlined attribute; format and dry run pass, none played yet.
