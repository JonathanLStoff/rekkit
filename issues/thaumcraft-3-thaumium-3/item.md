---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-armour-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Thaumium armour, goggles, Traveller boots: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~192k tokens.
Covers: thaumium_helmet, thaumium_chestplate, thaumium_leggings, thaumium_boots, goggles_of_revealing, boots_of_the_traveller
Read first: spec Thaumium tools and armour, Repair by vis, Goggles, robes and Traveller boots
Java: EventHandler:243-288
Files: planning/mods/thaumrust_3.contract/thaumium_helmet.json, planning/mods/thaumrust_3.contract/thaumium_chestplate.json, planning/mods/thaumrust_3.contract/thaumium_leggings.json, planning/mods/thaumrust_3.contract/thaumium_boots.json, planning/mods/thaumrust_3.contract/goggles_of_revealing.json, planning/mods/thaumrust_3.contract/boots_of_the_traveller.json

## Comments

### 2026-12-28T02:36:33Z · @test-smith

[test-smith] done: Contract A for the four thaumium armour pieces, Goggles of Revealing and Boots of the Traveller: 6 files, 26 scenarios, every outlined attribute covered at its level. Not played in game: the port does not have these items yet.
Files: planning/mods/thaumrust_3.contract/thaumium_helmet.json, planning/mods/thaumrust_3.contract/thaumium_chestplate.json, planning/mods/thaumrust_3.contract/thaumium_leggings.json, planning/mods/thaumrust_3.contract/thaumium_boots.json, planning/mods/thaumrust_3.contract/goggles_of_revealing.json, planning/mods/thaumrust_3.contract/boots_of_the_traveller.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done. TESTS: 26 scenarios added, none played (contract-check VERBOSE=1 lists the six items only as 'in the contract, not in the port'). cargo test passes (no new Rust tests, not this ticket). E2E: dry-run pass. contract-check SCHEMA=1 only prints the format, it does not validate files; coverage was checked by comparing covers and levels with features.json: nothing missing, nothing extra. e2e-gen added 6 trigger_items to e2e_actions.json (no draft marks on them); the 13 entries still marked draft there are other tickets' (candles, alembic, golem hats, scribing tools, research table, infusion altar) and were left. The other contract folder was not opened. The armour, anvil, repair and vis discount scenarios follow the shape of thaumaturges_robe.json in this same folder, with numbers from this ticket's Java. LEAST CERTAIN, check first when played: (1) the photo regions and min_changed 60 for the jar, alembic and crucible tags are computed from drawTagOnJar at 4 blocks and 70 degrees of view, never seen on screen; (2) the boots' water (1.5 to 2.4 times), jump (+1.6 to 2.1 blocks) and 12 block fall (3 to 5 less) ranges are calculated from the Java's numbers with vanilla gravity and drag, not measured. UNTESTED in play, for unit tests: rarity, enchantability, worn layers, no repair material on goggles and Traveller boots, nothing while flying, air speed 0.033, the tag's digits, tint and rows of five, recipes. Haste together with Traveller boots has no scenario: the original adds 0.007 a level, the spec chose the enchantment's own 0.015. No COMMAND NEEDED.

## Resolution

### 2026-12-28T02:36:33Z · @conductor

Contract A for the four thaumium armour pieces, Goggles of Revealing and Boots of the Traveller: 6 files, 26 scenarios, every outlined attribute covered at its level. Not played in game: the port does
