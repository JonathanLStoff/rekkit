---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:ent-test-goo-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Contract B: Falling flux goo

Write one contract file per id from the Java: its attributes_values (health, armour, damage) where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Take every number from the spec sections and Java, never from the port.  Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~82k tokens.
Covers: falling_flux_goo
Read first: spec Falling flux goo
Java: EntityFallingFluxGoo#j_
Files: planning/mods/thaumrust_3.contract_b/falling_flux_goo.json

## Comments

### 2026-12-27T23:58:17Z · @test-smith

[test-smith] done: Contract B for falling_flux_goo written: 6 scenarios, both L4 attributes covered. Not played: the mod has no code yet.
Files: planning/mods/thaumrust_3.contract_b/falling_flux_goo.json
STATUS: done
TESTS: 6 contract scenarios added, none played in game (nothing is built yet), so none has been seen to fail. The JSON parses; cargo test passes (1 test, already there).
E2E: dry-run pass; e2e-gen added nothing new. I did not confirm that the dry run reads contract_b files.
UNTESTED: the removal below y 1 or above y 256 after 100 ticks (EntityFallingFluxGoo:109), it needs a hole through the world's floor; an entity that does not start in goo dies on its first tick (:77), because the original entity is not registered and so cannot be summoned; falling through water, lava and fire (canFallBelow), left to flux_goo's contract; that it is drawn, which no scenario checks.
ASSUMPTION: the scenarios name the goo's state `layers`, 1 to 8 (metadata plus one). The outline and the spec sections I read give no property name.
No attributes_values: the entity has no health, armour or damage. No COMMAND NEEDED. I did not open or see the other contract folder.

## Resolution

### 2026-12-27T23:58:17Z · @conductor

Contract B for falling_flux_goo written: 6 scenarios, both L4 attributes covered. Not played: the mod has no code yet.
