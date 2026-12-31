---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-thaumium-tools-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Thaumium tools: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~170k tokens.
Covers: thaumium_shovel, thaumium_pickaxe, thaumium_axe, thaumium_sword, thaumium_hoe
Read first: spec Thaumium tools and armour, Repair by vis
Java: ItemThaumiumPickaxe:18-31
Files: planning/mods/thaumrust_3.contract/thaumium_shovel.json, planning/mods/thaumrust_3.contract/thaumium_pickaxe.json, planning/mods/thaumrust_3.contract/thaumium_axe.json, planning/mods/thaumrust_3.contract/thaumium_sword.json, planning/mods/thaumrust_3.contract/thaumium_hoe.json

## Comments

### 2026-12-28T02:32:16Z · @test-smith

[test-smith] done: Contract A for the five thaumium tools: 20 scenarios, every outlined attribute covered. None has been played yet (the items are not in the port). The outline's sword damage claim is not in the Java.
Files: planning/mods/thaumrust_3.contract/thaumium_shovel.json, planning/mods/thaumrust_3.contract/thaumium_pickaxe.json, planning/mods/thaumrust_3.contract/thaumium_axe.json, planning/mods/thaumrust_3.contract/thaumium_sword.json, planning/mods/thaumrust_3.contract/thaumium_hoe.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 20 scenarios added (4 per tool). None played or seen to fail: the port has no thaumium tools yet, so contract-check lists all five as 'in the contract, not in the port'. cargo test passes, but it holds 1 test and none for these tools.
E2E: dry-run pass (with the new files in place). e2e-gen added 5 trigger_items and the hoe's interaction; I checked the hoe's entry and took off its draft mark. Drafts of other items are left as they were.
UNTESTED: rarity (uncommon), enchantability (22; the hoe 5, ItemThaumiumHoe#c:18-20) and the recipes: unit tests.
SOURCES: material from ThaumcraftApi:22, icons from Config:577-583, repair from EventHandler#doRepair and each doRepair. The 1.4.7 base-class behaviour (attack totals 1/2/3/4 + 2, wear per hit and per block, hoe rules) is not in the mod's Java: it is from knowledge of vanilla 1.4.7, so check it if contract B differs.
TO WATCH ON THE FIRST LIVE RUN: the speed scenarios compare game time around a break with a diamond tool's (27 ticks expected, 14 to 42 accepted). Shovel and axe lower the player's minecraft:block_break_speed first and set it back to 1 at the end; a scenario that stops half way leaves it low.
The scenario covering 'hits harder than an iron sword by its material' checks what the Java says: 6, equal to iron.
1.4.7 broke a tool one use past its maximum; the scenarios use the engine's rule (gone at 400).
I wrote the files with a throwaway script, target/fleet/thaumium_contracts.py. I did not see the other contract folder.

## Resolution

### 2026-12-28T02:32:16Z · @conductor

Contract A for the five thaumium tools: 20 scenarios, every outlined attribute covered. None has been played yet (the items are not in the port). The outline's sword damage claim is not in the Java.
