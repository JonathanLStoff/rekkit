---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-robes-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Robes and Thaumometer: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `config get|set <option> [value]`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own. Rules that need a second player, a rejoin, a tooltip's text or a sound's name: unit tests, say so in `notes`.

Size: ~148k tokens.
Covers: thaumaturges_robe, thaumaturges_leggings, thaumaturges_boots, thaumometer
Read first: spec Goggles, robes and Traveller boots, Repair by vis, Thaumometer
Java: ItemRobeArmor:20-46
Files: planning/mods/thaumrust_3.contract/thaumaturges_robe.json, planning/mods/thaumrust_3.contract/thaumaturges_leggings.json, planning/mods/thaumrust_3.contract/thaumaturges_boots.json, planning/mods/thaumrust_3.contract/thaumometer.json

## Comments

### 2026-12-28T02:22:41Z · @test-smith

[test-smith] done: Contract A for the robe, leggings, boots and Thaumometer: 4 files, 14 scenarios, every outlined attribute covered at its level. Not played live: the items are not in the port yet.
Files: planning/mods/thaumrust_3.contract/thaumaturges_robe.json, planning/mods/thaumrust_3.contract/thaumaturges_leggings.json, planning/mods/thaumrust_3.contract/thaumaturges_boots.json, planning/mods/thaumrust_3.contract/thaumometer.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 14 scenarios added (4 for each robe piece, 2 for the Thaumometer). cargo test passes, but it has 1 test and none of it concerns these items. contract-check still exits 1 for the whole mod (nothing is ported yet); for these four ids it reports only 'in the contract, not in the port'.
E2E: dry-run pass; no scenario has been played live. e2e-gen added these items to the trigger items, no draft entries for them.
UNTESTED: rarity, enchantability, worn layer textures, 'not repairable' of the Thaumometer, and the needle's angles, 1/33 easing and rest position without a node: unit tests, said in each file's notes.
SOURCES: the sprite indexes (162-164), armour points and factor 25 come from the spec section, not checked against Config's Java; the rest from ItemRobeArmor, ItemThaumometer, WandManager, EventHandler and HandheldItemRenderer.
CHOICES: discounts are measured on the 100 vis infernal furnace because Math.round hides 1% and 2% on 25 vis. The durability scenario expects the item to break on reaching 400/375/325 wear, which is the current engine's rule, not read in the Java. The needle scenario's photo region and its 2000 and 400 pixel thresholds are taken from hud.json; tune them at the first live run if they are off.
INDEPENDENCE: the contract_b folder was not opened. I did read sibling files of contract A (enchanted_fabric, wands, gear, hud) for the step patterns, so the anvil, furnace, Repair and needle scenarios share their form and would share a mistake in it.
No COMMAND NEEDED.

### 2026-12-28T02:23:08Z · @test-smith

[test-smith] done: Corrected report (replaces the one collected at 21:22:40; only the E2E draft-entry note changed). Contract A for the robe, leggings, boots and Thaumometer: 4 files, 14 scenarios, every outlined attribute covered at its level. Not played live: the items are not in the port yet.
Files: planning/mods/thaumrust_3.contract/thaumaturges_robe.json, planning/mods/thaumrust_3.contract/thaumaturges_leggings.json, planning/mods/thaumrust_3.contract/thaumaturges_boots.json, planning/mods/thaumrust_3.contract/thaumometer.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 14 scenarios added (4 for each robe piece, 2 for the Thaumometer). cargo test passes, but it has 1 test and none of it concerns these items. contract-check still exits 1 for the whole mod (nothing is ported yet); for these four ids it reports only 'in the contract, not in the port'.
E2E: dry-run pass; no scenario has been played live. CORRECTION: the first report said e2e-gen drafted nothing for these items; its last run did add one draft interaction (Thaumometer on a bookshelf), now checked against the Java (no use method) and unmarked. Draft entries of other tickets' items were left as they are.
UNTESTED: rarity, enchantability, worn layer textures, 'not repairable' of the Thaumometer, and the needle's angles, 1/33 easing and rest position without a node: unit tests, said in each file's notes.
SOURCES: the sprite indexes (162-164), armour points and factor 25 come from the spec section, not checked against Config's Java; the rest from ItemRobeArmor, ItemThaumometer, WandManager, EventHandler and HandheldItemRenderer.
CHOICES: discounts are measured on the 100 vis infernal furnace because Math.round hides 1% and 2% on 25 vis. The durability scenario expects the item to break on reaching 400/375/325 wear, which is the current engine's rule, not read in the Java. The needle scenario's photo region and its 2000 and 400 pixel thresholds are taken from hud.json; tune them at the first live run if they are off.
INDEPENDENCE: the contract_b folder was not opened. I did read sibling files of contract A (enchanted_fabric, wands, gear, hud) for the step patterns, so the anvil, furnace, Repair and needle scenarios share their form and would share a mistake in it.
No COMMAND NEEDED.

### 2026-12-28T02:23:08Z · @conductor

Report filed, status not changed to done: issuectl close thaumcraft-3-robes: Error: validation: issue thaumcraft-3-robes already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T02:22:41Z · @conductor

Contract A for the robe, leggings, boots and Thaumometer: 4 files, 14 scenarios, every outlined attribute covered at its level. Not played live: the items are not in the port yet.
