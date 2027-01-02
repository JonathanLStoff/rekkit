---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-goo-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract A: Falling flux goo

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port.  Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~82k tokens.
Covers: falling_flux_goo
Read first: spec Falling flux goo
Java: EntityFallingFluxGoo#j_
Files: planning/mods/thaumrust_3.contract/falling_flux_goo.json

## Comments

### 2026-12-27T23:57:34Z · @test-smith

[test-smith] done: Contract file for falling_flux_goo: 5 level-4 scenarios covering both outlined attributes. Not played live: the port has no goo yet.
Files: planning/mods/thaumrust_3.contract/falling_flux_goo.json
STATUS: done
TESTS: 5 contract scenarios added, not run live (block and entity are not in the port yet); existing cargo test passes (1 test)
E2E: dry-run pass; e2e-gen added nothing new; contract-check lists no gap for falling_flux_goo
UNTESTED: the 300-tick limit and the removal outside the world's height (no short fall reaches either; unit test), the whole-block move when chunks around are not loaded (BlockFluxGoo:142-151, no command unloads part of the area), the StartX/Y/Z save of a falling entity (unit test).
ASSUMED NAMES (the spec gives none): block state property `layers` 1..8 = original meta + 1; entity id thaumrust_3:falling_flux_goo. No attributes_values: the entity is not living. I did not open the other contract folder.

## Resolution

### 2026-12-27T23:57:34Z · @conductor

Contract file for falling_flux_goo: 5 level-4 scenarios covering both outlined attributes. Not played live: the port has no goo yet.
