---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-8
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:hook-engineer
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: the game skips the soul forge's own recipes, their type is not registered

In the game all five recipe files data/oxidized_shards/recipe/soul_forge_*.json are skipped: "unregistered recipe serializer oxidized_shards:soul_forge". So corrupted essence, blank shards and the other forge-only recipes do not work, and most forge scenarios fail.

Do: in the hooks' register, call r.register_recipe_type("oxidized_shards:soul_forge") and r.register_raw_recipe_serializer("oxidized_shards:soul_forge", "oxidized_shards:soul_forge"), as mods/rustpower_2/hooks/src/lib.rs line 1131 does. Then check how hooks/src/forge.rs reads these recipes (its own table, or the host's recipes): the forge must find them once the files load, and not twice. Extend the registration test in lib.rs so it fails when a recipe type named in content/data/oxidized_shards/recipe is not registered, if the test fixture can show it; else say so.

Files: mods/oxidized_shards/hooks/src/{lib,forge}.rs. Done when: make hooks-cargo MOD=oxidized_shards CMD=test, make agent-gate and make check-mods for oxidized_shards pass. The run in the game is the conductor's; that does not make this ticket partial.

## Comments

### 2026-12-28T22:17:11Z · @hook-engineer

[hook-engineer] done: The soul forge's recipe type and its raw JSON serializer are registered, so the engine should no longer skip the five soul_forge_*.json files; a test fails if either registration is missing. Not yet seen in the game.
Files: mods/oxidized_shards/hooks/src/forge.rs, mods/oxidized_shards/hooks/src/lib.rs
STATUS: done
HOOKS: register (forge::register, called from lib.rs) -> register_recipe_type and register_raw_recipe_serializer for oxidized_shards:soul_forge.
HOW THE FORGE READS THEM: forge.rs has no recipe table of its own. It reads the host's recipes_of_type("oxidized_shards:soul_forge") once, caches them, and drops the cache in tags_updated on ServerDataLoad (new world or /reload). So the recipes have one source and are not found twice; no change was needed there. This is from reading the code and the host method's doc, not from a run in the game.
TEST: every_recipe_type_of_the_content_is_registered reads each 'type' in content/data/oxidized_shards/recipe that starts with oxidized_shards: and registers its serializer a second time. The engine's list of installed serializers is private, but it refuses a duplicate by name, and the test expects that refusal (with a control that a single registration is accepted). Checked by removing each line: without the serializer the new test fails; without the type nothing_the_mod_registers_is_refused fails ('names unregistered recipe type'). The fixture does not load the recipe files, so parsing of ingredient/result/time is not covered by a unit test: in the game look for the log line 'oxidized_shards:soul_forge: recipe ... cannot be read, skipped'.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo MOD=oxidized_shards CMD=test pass (60 tests).

## Resolution

### 2026-12-28T22:17:11Z · @conductor

The soul forge's recipe type and its raw JSON serializer are registered, so the engine should no longer skip the five soul_forge_*.json files; a test fails if either registration is missing. Not yet s
