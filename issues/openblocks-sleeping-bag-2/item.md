---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:sleep-sleeping-bag-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sleeping_bag: contract (writer B)

Write the contract for sleeping_bag from the Java, independently of writer A: chest armour (type 1, iron, render index 2), stack size 1, the right click swap, the refusals and their messages, the sleep and waking, the spawn and position restore, the recipe, and a scenario per attribute of planning/mods/openblocks.features.json (sleep.features.json). Done: the file exists and make contract-check passes for sleeping_bag.

Size: ~60k tokens.
Covers: sleeping_bag, sleep_bag_checks, sleep_bag_spawn_position, sleep_bag_isinbed_patch, sleep_bag_render
Read first: spec sleeping_bag
Java: openblocks.common.item.ItemSleepingBag#func_77659_a, openblocks.common.item.ItemSleepingBag#onArmorTick, openblocks.common.item.ItemSleepingBag#canPlayerSleep, openblocks.common.item.ItemSleepingBag#getOutOfSleepingBag, openblocks.common.item.ItemSleepingBag#sleepSafe
Files: planning/mods/openblocks.contract_b/sleeping_bag.json

## Comments

### 2026-12-30T01:03:38Z · @test-smith

[test-smith] done: Writer B contract for sleeping_bag written (13 scenarios); py -3 target/fleet/check_b.py sleeping_bag passes (only the normal 'in the contract, not in the port' line).
Files: planning/mods/openblocks.contract_b/sleeping_bag.json
Item id openblocks:sleeping_bag (outline id), sprite openblocks/textures/items/sleepingbag.png, max_stack 1, durability 240 and armor 6 / toughness 0 are vanilla iron chest values (not in the Java). Recipe from Config.java:719-721 (ShapedOreRecipe, 'cc ' / 'www' / 'ccw', carpet and wool as blocks = any colour). Java read: ItemSleepingBag 51-313, ModelSleepingBag 7-39, SleepingBagRenderHandler 9-17. Lang: openblocks.misc.oh_no_ground = 'You want to sleep on THAT!?'; tile.bed.noSleep and tile.bed.notSafe are vanilla 1.7 texts (regexes 'only sleep at night', 'monsters nearby'). Scenarios use ctl 'player' with a regex on "sleeping" for the sleeping flag and ctl 'command' with data get entity @s equipment.chest: the builder/harness must answer those names; confirm on the dry run. Not testable by any step, named here: the bag's 'refuses when asleep or dead, silently' (absence of chat); 'the bag never sets a spawn' and the Spawn tag (no spawn readout); 'creative tab from base' and 'render index 2'; 'only the chest slot takes it' (no step puts an armour piece into another slot); 'no sky' message (needs a dimension without sky); the isInBed patch gaps and sleeping_bag_broken (no port); the 'ground gone' half of can_continue; other sleepers drawn at offset 1.7 (needs a second player); the chest model's box sizes (a photo while asleep is only a rough check, the sleep pose itself changes the picture). Sound of sleep and wake: none in the harness.

## Resolution

### 2026-12-30T01:03:38Z · @conductor

Writer B contract for sleeping_bag written (13 scenarios); py -3 target/fleet/check_b.py sleeping_bag passes (only the normal 'in the contract, not in the port' line).
