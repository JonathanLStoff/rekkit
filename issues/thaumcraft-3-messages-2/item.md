---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o3-test-misc-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Messages, regeneration, sounds, recipes: contract B

One contract file for each of networking, chunk_regeneration, sounds, owner_protection, block_recipes and smelting_bonus, with a scenario for every attribute in the outline at its level. Numbers from the spec and the Java, never from the port. Work alone from these sources. Rolls are tested by a fixed seed in unit tests or by chances set to 100 in the config, not waited for; note in the file what the port must offer for that (for research: the operator command of o3-research-player). Done: the files parse and every attribute is named in a covers. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~130k tokens.
Covers: networking, chunk_regeneration, sounds, owner_protection, block_recipes, smelting_bonus
Read first: spec Network messages, Chunk regeneration, Sounds, Warded objects destroy ender pearls, Recipes of blocks, Smelting bonus and other mods' metals
Files: planning/mods/thaumrust_3.contract_b/networking.json, planning/mods/thaumrust_3.contract_b/chunk_regeneration.json, planning/mods/thaumrust_3.contract_b/sounds.json, planning/mods/thaumrust_3.contract_b/owner_protection.json, planning/mods/thaumrust_3.contract_b/block_recipes.json, planning/mods/thaumrust_3.contract_b/smelting_bonus.json

## Comments

### 2026-12-28T01:38:22Z · @test-smith

[test-smith] done: Contract B written for networking, chunk_regeneration, sounds, owner_protection, block_recipes and smelting_bonus: 56 scenarios, every outlined attribute named in a covers at its level. Four attributes are only partly provable in play (see UNTESTED).
Files: planning/mods/thaumrust_3.contract_b/networking.json, planning/mods/thaumrust_3.contract_b/chunk_regeneration.json, planning/mods/thaumrust_3.contract_b/sounds.json, planning/mods/thaumrust_3.contract_b/owner_protection.json, planning/mods/thaumrust_3.contract_b/block_recipes.json, planning/mods/thaumrust_3.contract_b/smelting_bonus.json
STATUS: done. TESTS: 56 scenarios added (3, 2, 1, 9, 32, 9), none played: the port does not have these features yet, so none has been seen to fail or pass. The files parse and use only steps of planning/harness.md. cargo test passes (1 existing test, none added). E2E: dry-run pass, but its step count (56116) was the same before and after these files, so it does not read contract_b and says nothing about them. e2e-gen added nothing.
UNTESTED in play: (1) chunk_regeneration, switch on: the scenario naming this attribute shows only the 'once' half (a chunk saved under the current key is not worked again); it passes on a port with no regeneration at all. (2) networking, server config: shows only the default allow_warded_stone. (3) networking, sparkle: shows a sparkle that ends, not the 64 blocks; the photo differs by anything that changes in 100 ticks. (4) sounds: /playsound accepts any name, so it fails only by what the client logs. A broken message being refused, and the absence of a message, cannot be shown by a step either. Each file's notes list the unit tests that must prove these.
COMMAND NEEDED: set a World_Regeneration switch and regen_key in the running game, or run a scenario over a restart with a changed config.
COMMAND NEEDED: a second client whose config differs from the server's.
COMMAND NEEDED: a second player at 63 and 65 blocks.
COMMAND NEEDED: read back which sound the client last played.
COMMAND NEEDED: a golem owned by another player, if the port does not read the original's Owner tag (a name) from /summon.
ASSUMPTIONS: 'aspect get' on an empty jar answers a number, 0; dyes are today's dye items (the original's black, brown, blue and white are ink sac, cocoa beans, lapis, bone meal); obfuscated vanilla items were identified by their id order.
The other writer's folder was not opened. I ran contract-compare once and printed only its number of lines, and contract-check with only its last lines, neither showing the other contract's content. The generator is target/fleet/messages2_gen.py (not part of the repo).

## Resolution

### 2026-12-28T01:38:23Z · @conductor

Contract B written for networking, chunk_regeneration, sounds, owner_protection, block_recipes and smelting_bonus: 56 scenarios, every outlined attribute named in a covers at its level. Four attribute
