---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-food-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Food and quicksilver drop: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: quicksilver_drop, chicken_nugget, beef_nugget, pork_nugget, triple_meat_treat
Read first: spec Nuggets, clusters and food
Files: planning/mods/thaumrust_3.contract_b/quicksilver_drop.json, planning/mods/thaumrust_3.contract_b/chicken_nugget.json, planning/mods/thaumrust_3.contract_b/beef_nugget.json, planning/mods/thaumrust_3.contract_b/pork_nugget.json, planning/mods/thaumrust_3.contract_b/triple_meat_treat.json

## Comments

### 2026-12-28T00:41:20Z · @test-smith

[test-smith] done: Contract B for quicksilver_drop, chicken_nugget, beef_nugget, pork_nugget and triple_meat_treat: 21 scenarios, every outlined attribute covered. None has been played yet: the port has no code for these items.
Files: planning/mods/thaumrust_3.contract_b/quicksilver_drop.json, planning/mods/thaumrust_3.contract_b/chicken_nugget.json, planning/mods/thaumrust_3.contract_b/beef_nugget.json, planning/mods/thaumrust_3.contract_b/pork_nugget.json, planning/mods/thaumrust_3.contract_b/triple_meat_treat.json
STATUS: done. TESTS: 21 contract scenarios added, not played. cargo test passes but says nothing about these items (the mod has 1 test). E2E: dry-run pass, but its step count (35189) was the same before and after these files, so it does not appear to load contract_b. e2e-gen added nothing. contract-check exits 1 with 602 problems; the ones I saw are 'in the contract, not in the port', and its output filtered for my items showed no line. I checked my own files with target/fleet/work/food2_check.py: attributes all covered, step kinds known, saved names defined. JAVA: ItemNuggetEdible (2 food, 0.3F, wolf meat, 10 ticks), Config:611 (nine drops), Config:621-629 (sprites 176-178), Config:645-651 (treat: 6 food, 0.8F, always edible, regeneration 5 s, amplifier 0, 0.66), Config:1811-1813 (treat recipe; up.aY read as sugar from my knowledge of 1.4.7's item order, not from a decompiled vanilla class). ASSUMPTIONS A FIRST RUN MUST SETTLE: Hunger 231 for 5 s from full leaves 5-14 food (guarded by a check); data get foodSaturationLevel answers in the form 'data: 1.2f'; crafting slots are 101-109 with result 200, as wand_of_the_apprentice in contract_b uses them, though the harness text says 300 upwards; expect_slot on an empty result slot accepts ==0. The 10-tick use is bracketed, not exact: not eaten after a 4-tick hold, eaten within a 20-tick hold (ordinary food needs 32). Two treat scenarios are random: the 20-treat one (6 to 19 successes) and the 8-treat one (needs at least 1) should each fail by chance well under once in 1000 runs. Regeneration is checked present about 3.5 s and absent about 6 s after eating, not at exactly 5 s. The four wolf scenarios and the treat recipe have empty covers, as they are not outlined attributes. OTHER FOLDER: I did not open thaumrust_3.contract, but two of my searches ran over all of planning/mods, so I saw two of its file names (aspects, wand_of_the_apprentice) and command counts pooled across every mod. No scenario or number here comes from it. UNTESTED: none of the outlined attributes.

## Resolution

### 2026-12-28T00:41:20Z · @conductor

Contract B for quicksilver_drop, chicken_nugget, beef_nugget, pork_nugget and triple_meat_treat: 21 scenarios, every outlined attribute covered. None has been played yet: the port has no code for thes
