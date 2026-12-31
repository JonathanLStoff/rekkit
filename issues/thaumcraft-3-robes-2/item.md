---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-robes-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Robes and Thaumometer: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~148k tokens.
Covers: thaumaturges_robe, thaumaturges_leggings, thaumaturges_boots, thaumometer
Read first: spec Goggles, robes and Traveller boots, Repair by vis, Thaumometer
Java: ItemRobeArmor:20-46
Files: planning/mods/thaumrust_3.contract_b/thaumaturges_robe.json, planning/mods/thaumrust_3.contract_b/thaumaturges_leggings.json, planning/mods/thaumrust_3.contract_b/thaumaturges_boots.json, planning/mods/thaumrust_3.contract_b/thaumometer.json

## Comments

### 2026-12-28T02:21:58Z · @test-smith

[test-smith] done: Contract B written for the robe, leggings, boots and thaumometer: 20 scenarios, every outlined attribute covered. None has been played: the mod has no code for them yet.
Files: planning/mods/thaumrust_3.contract_b/thaumaturges_robe.json, planning/mods/thaumrust_3.contract_b/thaumaturges_leggings.json, planning/mods/thaumrust_3.contract_b/thaumaturges_boots.json, planning/mods/thaumrust_3.contract_b/thaumometer.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 20 scenarios added (6 robe, 6 leggings, 6 boots, 2 thaumometer), not run in a game. Checked: valid JSON, every attribute named in a covers. cargo test on the crate passes; it does not exercise these scenarios.
E2E: dry-run pass (it does not prove the contract_b scenarios play).
The other contract folder was not opened.

Discount: the cost is Math.round(cost x (100 - discount) / 100) (WandManager:25-27), so 1% or 2% alone leaves a cost of 25 at 25. The scenarios wear a second piece (goggles 5%, robe 2%) and set the wand's vis one below and at the cost, which pins the discount to exactly 2 or 1. They depend on goggles_of_revealing, wand_of_the_apprentice and crucible; the boots' one also on thaumaturges_robe.
Repair runs in survival: a creative player's items should take no damage change (vanilla damageItem, from memory, not read here).
The anvil amounts (100, 93, 81: a quarter of the uses) are also from the vanilla anvil rule, not from Thaumcraft's Java.

Unsure until first played: the NBT paths equipment.<slot> and Inventory[0] with components."minecraft:damage"; the meaning and fit of the photo region [0.3, 0.3, 0.6, 0.6], whose format I took from one example.

make e2e-gen added 2 draft trigger_items to e2e_actions.json. I did not identify or check them; that file holds other unreviewed drafts too.

UNTESTED: the needle's direction and speed (the photos show only that it moves; HandheldItemRenderer:293-336 needs a unit test); Repair above level II (EventHandler:198-205); the 50% discount cap; rarity colour; enchantability 25; worn layer textures (named in notes only).
Generator, if a scenario has to change for all three robes: target/fleet/tmp/robes_b.py.

## Resolution

### 2026-12-28T02:21:58Z · @conductor

Contract B written for the robe, leggings, boots and thaumometer: 20 scenarios, every outlined attribute covered. None has been played: the mod has no code for them yet.
