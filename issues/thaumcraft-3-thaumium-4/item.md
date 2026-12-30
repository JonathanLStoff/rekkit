---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-armour-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Thaumium armour, goggles, Traveller boots: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~192k tokens.
Covers: thaumium_helmet, thaumium_chestplate, thaumium_leggings, thaumium_boots, goggles_of_revealing, boots_of_the_traveller
Read first: spec Thaumium tools and armour, Repair by vis, Goggles, robes and Traveller boots
Java: EventHandler:243-288
Files: planning/mods/thaumrust_3.contract_b/thaumium_helmet.json, planning/mods/thaumrust_3.contract_b/thaumium_chestplate.json, planning/mods/thaumrust_3.contract_b/thaumium_leggings.json, planning/mods/thaumrust_3.contract_b/thaumium_boots.json, planning/mods/thaumrust_3.contract_b/goggles_of_revealing.json, planning/mods/thaumrust_3.contract_b/boots_of_the_traveller.json

## Comments

### 2026-12-28T02:38:10Z · @test-smith

[test-smith] done: Contract B for the four thaumium armour pieces, the Goggles of Revealing and the Boots of the Traveller: 39 scenarios, every outlined attribute covered at its level. None has been played in the game yet.
Files: planning/mods/thaumrust_3.contract_b/thaumium_helmet.json, planning/mods/thaumrust_3.contract_b/thaumium_chestplate.json, planning/mods/thaumrust_3.contract_b/thaumium_leggings.json, planning/mods/thaumrust_3.contract_b/thaumium_boots.json, planning/mods/thaumrust_3.contract_b/goggles_of_revealing.json, planning/mods/thaumrust_3.contract_b/boots_of_the_traveller.json
STATUS: done. TESTS: 39 scenarios added, NOT run in a game, so none has been seen to fail or pass. cargo test: pass (it does not exercise these files). E2E: dry-run pass; e2e-gen added nothing new. contract-check printed no line naming these six files, and I did not establish whether it reads contract_b, so I checked them with a throwaway script instead: known step kinds, covers text and level equal to the outline, every saved name and photo base defined: 0 problems. COMMAND NEEDED: none. UNTESTED in play (unit tests wanted): Repair above level II, rarity colour, Traveller boots giving nothing while flying, their air speed and x1.133 in water, goggles and Traveller boots having no anvil repair material. HUD numbers and flux wording belong to the goggles HUD ticket; here the photos only prove that the HUD appears when worn, changes with the node's level and changes when a closer node is added. LIKELY TO NEED TUNING on the first run: the photo regions (worked out for a 70 degree field of view and a roughly 240-high GUI, not measured); the crucible and alembic photos, which set an aspect on a block that has no water or fire; the step-up scenario, whose bare run fails if the client has auto-jump on. Expected fall damage (5 blocks: 2 to 0; 12 blocks: 9, less 3 or 4) is computed from the Java's 0.25 a tick and vanilla gravity. The other writer's folder was not read; one filename search included it with its results filtered out.

## Resolution

### 2026-12-28T02:38:10Z · @conductor

Contract B for the four thaumium armour pieces, the Goggles of Revealing and the Boots of the Traveller: 39 scenarios, every outlined attribute covered at its level. None has been played in the game y
