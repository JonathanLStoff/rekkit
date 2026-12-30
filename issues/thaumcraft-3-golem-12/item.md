---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-cores-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem cores: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: golem_animation_core_basic, golem_animation_core_speed, golem_animation_core_intelligence, golem_animation_core_perception, golem_animation_core_strength
Read first: spec Golem cores and accessories
Files: planning/mods/thaumrust_3.contract_b/golem_animation_core_basic.json, planning/mods/thaumrust_3.contract_b/golem_animation_core_speed.json, planning/mods/thaumrust_3.contract_b/golem_animation_core_intelligence.json, planning/mods/thaumrust_3.contract_b/golem_animation_core_perception.json, planning/mods/thaumrust_3.contract_b/golem_animation_core_strength.json

## Comments

### 2026-12-28T00:49:29Z · @test-smith

[test-smith] done: Contract B for the five golem animation cores: facts from ItemGolemCore and 15 scenarios covering all 10 attributes. Not played yet: the items are not in the port.
Files: planning/mods/thaumrust_3.contract_b/golem_animation_core_basic.json, planning/mods/thaumrust_3.contract_b/golem_animation_core_speed.json, planning/mods/thaumrust_3.contract_b/golem_animation_core_intelligence.json, planning/mods/thaumrust_3.contract_b/golem_animation_core_perception.json, planning/mods/thaumrust_3.contract_b/golem_animation_core_strength.json
STATUS: done
TESTS: 15 scenarios added (3 per core: 1 tooltip at L2, 2 infusion at L4), none run in play. cargo test passes, but it does not exercise these files. contract-check reports only 'in the contract, not in the port' for the five cores. All five files parse as JSON.
E2E: dry-run pass; e2e-gen added nothing new. I did not confirm that either the dry run or contract-check reads contract_b, so neither is proof that these steps are well formed.
UNTESTED: the infusion recipes that make the cores themselves (Config:1282-1331) have no scenario here, as no outlined attribute names them; the speed core's is in contract_b/infusion_crafting.json. Rarity (rare) has no direct check; the tooltip photos compare against a rare item of the same name. The exact vis costs of the 50-vis golems are not measured; the wood golem scenario only shows that 40 vis is enough for one and not for a second.
FACTS: sprite ss_core.png#181+meta, stack 64, no durability, name 'Golem Animation Core', tooltip words from ItemGolemCore#a. Golem recipes Config:1333-1382 and 1416-1475; tallow skips core 2 and straw skips core 4, and both are tested as making nothing.
ASSUMPTIONS TO CHECK ON THE FIRST RUN: (1) the golem item keeps its core as custom_data {core:N}, as the golem files in contract_b already have it; the Java used item damage. (2) The tooltip scenarios need the engine to honour item_model, item_name, rarity and lore on a minecraft:paper, and assume the word is drawn grey, as I recall 1.4.7 doing for lines under the name (not checked in the Java). (3) The photo region is an estimate based on the wand contracts. (4) Obfuscated names read as: up.aH brick, amq.bp stone bricks, up.T wheat, up.o iron ingot. amq.bp fits its four variants at Config:1967-1970 and up.aH its Earth and Fire aspects at Config:1856; up.T and up.o come from the 1.4.7 field order only.
PROCESS: I did not open or search the other contract folder. In contract_b I read parts of infusion_crafting.json and wand_of_the_adept.json, and searched others for the format. The hooks refused a read of scripts/e2e_harness.py, and refused an inline generator and a sed command; I wrote the files by hand with Write instead.

## Resolution

### 2026-12-28T00:49:29Z · @conductor

Contract B for the five golem animation cores: facts from ItemGolemCore and 15 scenarios covering all 10 attributes. Not played yet: the items are not in the port.
