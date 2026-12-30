---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:o2-test-misc-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Enchantments, loot, config and object aspects: contract B

Write one contract file for each of enchantments, chest_loot, config, aspects, with a scenario for every attribute in the outline at its level, numbers from the spec and the Java, never from the port. Work alone from these sources. Effects that need a rare roll are to be asked for by a test command or a prepared node, not waited for; note in the file what the port must offer for that. Done: the files parse and every attribute is named in a covers. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~110k tokens.
Covers: enchantments, chest_loot, config, aspects
Read first: spec Enchantment definitions, Chest loot tables, Config file, Object aspect tables, Aspects of items
Java: Config:1843-1862
Files: planning/mods/thaumrust_3.contract_b/enchantments.json, planning/mods/thaumrust_3.contract_b/chest_loot.json, planning/mods/thaumrust_3.contract_b/config.json, planning/mods/thaumrust_3.contract_b/aspects.json

## Comments

### 2026-12-28T00:36:22Z · @test-smith

[test-smith] done: Contract B for enchantments, chest_loot, config and aspects: 77 scenarios, every outlined attribute covered at its level. Config is covered only through two defaults that show in play. No scenario has run in game yet.
Files: planning/mods/thaumrust_3.contract_b/enchantments.json, planning/mods/thaumrust_3.contract_b/chest_loot.json, planning/mods/thaumrust_3.contract_b/config.json, planning/mods/thaumrust_3.contract_b/aspects.json
STATUS: done
TESTS: 77 scenarios added (enchantments 22, chest_loot 11, config 3, aspects 41); written from the Java, never run in game, never seen to fail. cargo test passes, but it holds none of these.
E2E: dry-run pass (e2e-gen added nothing). I did not confirm that the dry run reads contract_b; that the files parse and that every attribute is in a covers at its level was checked separately.
I did not open or see planning/mods/thaumrust_3.contract/. I read crucible.json, air_crystal_cluster.json and amber_bearing_stone.json in contract_b for the step syntax.
COMMAND NEEDED: read one config value (for example `config get <key>`), and a way to start with a changed value.
UNTESTED in play, so for unit tests:
- config: the written file, every default except allow_warded_stone and portablehole_blacklist, and any changed value being used. The iron door is also in the fixed blacklist (CommonProxy:212), so its scenario cannot tell the option from the fixed list.
- aspects: names, meanings, elements, aggressive flags and colours (listed in aspects.json); reduceAmount refusing when there is too little; which of several tied aspects is dropped (the original follows hash order, the scenarios take any).
- aspects, table items left out: tin, silver and lead clusters and nuggets (they depend on another mod's metal); phials for 3 of the 48 aspects only; wisp essence of whatever aspect the wisp has.
- aspects, only partly checked because the recipe changed since 1.4.7 or is an arcane or infusion one: golden apple, iron door, oak door, carrot on a stick, thaumometer, goggles.
- chest_loot: exact weights and stack counts (listed in chest_loot.json).
- enchantments: weights, costs and names (listed in enchantments.json).
The port must offer: `aspect get` answering 0 for an absent aspect, `aspect set` refusing an unknown name, loot added to the tables so that /loot shows it, and the six enchantments in #minecraft:in_enchanting_table.
The item names in aspects.json come from my reading of the obfuscated 1.4.7 field order, checked against what each entry's aspects suggest, not against a mapping file.
The files were made by target/tc3_ench_b_gen.py (not committed).

## Resolution

### 2026-12-28T00:36:22Z · @conductor

Contract B for enchantments, chest_loot, config and aspects: 77 scenarios, every outlined attribute covered at its level. Config is covered only through two defaults that show in play. No scenario has
