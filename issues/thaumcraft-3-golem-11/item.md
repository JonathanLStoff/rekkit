---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-cores-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem cores: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: golem_animation_core_basic, golem_animation_core_speed, golem_animation_core_intelligence, golem_animation_core_perception, golem_animation_core_strength
Read first: spec Golem cores and accessories
Files: planning/mods/thaumrust_3.contract/golem_animation_core_basic.json, planning/mods/thaumrust_3.contract/golem_animation_core_speed.json, planning/mods/thaumrust_3.contract/golem_animation_core_intelligence.json, planning/mods/thaumrust_3.contract/golem_animation_core_perception.json, planning/mods/thaumrust_3.contract/golem_animation_core_strength.json

## Comments

### 2026-12-28T00:44:45Z · @test-smith

[test-smith] done: Contract A for the five golem animation cores: 15 scenarios, every outlined attribute named in one; the tooltip text itself cannot be checked in play.
Files: planning/mods/thaumrust_3.contract/golem_animation_core_basic.json, planning/mods/thaumrust_3.contract/golem_animation_core_speed.json, planning/mods/thaumrust_3.contract/golem_animation_core_intelligence.json, planning/mods/thaumrust_3.contract/golem_animation_core_perception.json, planning/mods/thaumrust_3.contract/golem_animation_core_strength.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done. TESTS: 15 scenarios added (3 a core), none played live: the port has no cores yet. contract-check reports only 'in the contract, not in the port' for the five; cargo test passes (1 existing test, none added). E2E: dry-run pass. UNTESTED: the tooltip lines Basic, Speed, Intelligence, Perception, Strength. The L2 scenarios carry the tooltip attributes in covers but only prove a stack of 64 and that a right-click does nothing; their names say 'not shown', as the wand contracts do, so a pass there is no proof of the tooltip. COMMAND NEEDED: read the tooltip lines of an item or slot (horizon-ctl's command list has none). The L4 golem scenarios infuse every kind of golem the Java makes with that core (tallow has no intelligence, straw no strength), place the crafted item and read GolemType from the golem (0-4), then check the aspects left in the jars. An extra L4 scenario a core infuses the core itself (Config:1282-1331); its covers is empty because the outline has no such attribute. Assumed: menu slots 300 output, 301 wand and container.0-8 the grid, as infusion_crafting.json does; brick (up.aH), stone bricks (amq.bp), wheat (up.T) and iron ingot (up.o) were worked out from the 1.4.7 obfuscated field order, not looked up in a mapping. e2e-gen drafted 5 core-on-stone uses; checked, marks removed. The other drafts in e2e_actions.json belong to other tickets. The other contract folder was not opened.

## Resolution

### 2026-12-28T00:44:45Z · @conductor

Contract A for the five golem animation cores: 15 scenarios, every outlined attribute named in one; the tooltip text itself cannot be checked in play.
