---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o3-test-misc-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Messages, regeneration, sounds, recipes: contract A

One contract file for each of networking, chunk_regeneration, sounds, owner_protection, block_recipes and smelting_bonus, with a scenario for every attribute in the outline at its level. Numbers from the spec and the Java, never from the port. Work alone from these sources. Rolls are tested by a fixed seed in unit tests or by chances set to 100 in the config, not waited for; note in the file what the port must offer for that (for research: the operator command of o3-research-player). Done: the files parse and every attribute is named in a covers. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~130k tokens.
Covers: networking, chunk_regeneration, sounds, owner_protection, block_recipes, smelting_bonus
Read first: spec Network messages, Chunk regeneration, Sounds, Warded objects destroy ender pearls, Recipes of blocks, Smelting bonus and other mods' metals
Files: planning/mods/thaumrust_3.contract/networking.json, planning/mods/thaumrust_3.contract/chunk_regeneration.json, planning/mods/thaumrust_3.contract/sounds.json, planning/mods/thaumrust_3.contract/owner_protection.json, planning/mods/thaumrust_3.contract/block_recipes.json, planning/mods/thaumrust_3.contract/smelting_bonus.json

## Comments

### 2026-12-28T01:39:00Z · @test-smith

[test-smith] done: Contract A for networking, chunk_regeneration, sounds, owner_protection, block_recipes and smelting_bonus: 21 scenarios, every attribute named in a covers. Five attributes are only partly shown in play and need unit tests, one of them (regeneration with a switch on) not at all.
Files: planning/mods/thaumrust_3.contract/networking.json, planning/mods/thaumrust_3.contract/chunk_regeneration.json, planning/mods/thaumrust_3.contract/sounds.json, planning/mods/thaumrust_3.contract/owner_protection.json, planning/mods/thaumrust_3.contract/block_recipes.json, planning/mods/thaumrust_3.contract/smelting_bonus.json
STATUS: done
TESTS: 21 scenarios added (networking 3, chunk_regeneration 1, sounds 1, owner_protection 5, block_recipes 9, smelting_bonus 2). None has been played: there is no port to run them against. cargo test passes, but it holds one test and none of it is about these files. All six files parse and each attribute has a scenario at its outline level.
E2E: dry-run pass; e2e-gen added nothing new.
UNTESTED, although a scenario names it in covers (the scenario's name says 'not shown'):
- chunk_regeneration 'with a switch on ... gets that step, once': nothing of the switched-on half is shown, only that a chunk gets nothing more over three reloads with all switches off.
- networking 'every message survives ...': only research finished (popup) is seen to arrive; round trips and refusal of broken messages need unit tests.
- networking 'the client uses the server's config': only that warded stone cannot be mined under the default; client and server configs that differ are not shown.
- networking 'a sparkle is seen by players within 64 blocks': only the player who makes it is shown.
- sounds: /playsound answers the same for a missing sound, so the scenario only shows the ids can be asked for. The 53 files need a unit test over the assets.
- smelting_bonus: tin, silver, lead, the six excluded dusts and the fixed-seed roll need unit tests; iron, gold, quicksilver, the three meats and copper are shown in play.
Each file's notes say what the port must offer for its unit tests.
COMMAND NEEDED: change a config option for a test (World_Regeneration switches and regen_key).
COMMAND NEEDED: a second player, and a server whose config differs from the client's.
COMMAND NEEDED: tell which sound file the client played.
ASSUMPTIONS: vanilla ids were worked out from the obfuscated 1.4.7 names by id order (nether star, trapdoor, piston, dispenser, brewing stand and others). The guardian scenario makes the stranger with /data, so the guardian must save Owner as a UUID of four ints.
I did not open contract_b. The files were written by target/fleet/scratch/tc3_messages.py; the JSON files are the source from here on.

## Resolution

### 2026-12-28T01:39:00Z · @conductor

Contract A for networking, chunk_regeneration, sounds, owner_protection, block_recipes and smelting_bonus: 21 scenarios, every attribute named in a covers. Five attributes are only partly shown in pla
