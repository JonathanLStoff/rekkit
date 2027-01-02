---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-food-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Food and quicksilver drop: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~170k tokens.
Covers: quicksilver_drop, chicken_nugget, beef_nugget, pork_nugget, triple_meat_treat
Read first: spec Nuggets, clusters and food
Files: planning/mods/thaumrust_3.contract/quicksilver_drop.json, planning/mods/thaumrust_3.contract/chicken_nugget.json, planning/mods/thaumrust_3.contract/beef_nugget.json, planning/mods/thaumrust_3.contract/pork_nugget.json, planning/mods/thaumrust_3.contract/triple_meat_treat.json

## Comments

### 2026-12-28T00:40:08Z · @test-smith

[test-smith] done: Contract A for quicksilver_drop, chicken/beef/pork nugget and triple_meat_treat: facts and 15 scenarios from the Java; every outlined attribute is covered. None has been played yet, as the port has no such items.
Files: planning/mods/thaumrust_3.contract/quicksilver_drop.json, planning/mods/thaumrust_3.contract/chicken_nugget.json, planning/mods/thaumrust_3.contract/beef_nugget.json, planning/mods/thaumrust_3.contract/pork_nugget.json, planning/mods/thaumrust_3.contract/triple_meat_treat.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 15 scenarios added, not run live (items not in the port yet, so not seen to fail or pass); cargo test passes.
E2E: dry-run pass. contract-check still exits 1 for the mod: for these five items only 'in the contract, not in the port'; the rest is other tickets' work.
UNTESTED: Triple Meat Treat's shapeless recipe (Config:1812) and the Infernal Furnace bonuses (Config:616, 623, 626, 629): not attributes of these items. Quicksilver drops in the furnace belong to the furnace's ticket.
JAVA: ItemNugget#b(int) icon 144+meta; Config:611 nine drops; ItemNuggetEdible ctor (2, 0.3, wolf food) and c_ = 10 ticks; Config:645-651 treat (6, 0.8, wolf food, always edible, ll.l 5 s level 0 chance 0.66).
ASSUMPTIONS to check on the first live run: use_item seconds are close to real ticks (0.2 s must not finish a nugget, 0.9 s must); the hurt wolf is tame from its Owner NBT and interact_entity keeps the held item; the drain to a food level <= 14 uses Hunger 255 for 100 ticks on easy.
CHANCE: 16 treats at 66%: at least 3 and at most 15 must give Regeneration. A correct port fails this about 1 run in 750 (all 16 hit). That scenario takes at least 128 s of game time.
e2e-gen added four trigger_items to e2e_actions.json, the four foods: checked, all have a right-click use.
No COMMAND NEEDED. The contract_b folder was not opened.

## Resolution

### 2026-12-28T00:40:08Z · @conductor

Contract A for quicksilver_drop, chicken/beef/pork nugget and triple_meat_treat: facts and 15 scenarios from the Java; every outlined attribute is covered. None has been played yet, as the port has no
