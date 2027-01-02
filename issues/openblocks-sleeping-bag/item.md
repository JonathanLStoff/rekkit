---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:sleep-sleeping-bag-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: sleeping_bag: contract (writer A)

Write the contract for sleeping_bag from the Java: chest armour (type 1, iron, render index 2), stack size 1, the right click swap, the refusals and their messages, the sleep and waking, the spawn and position restore, the recipe, and a scenario per attribute of planning/mods/openblocks.features.json (sleep.features.json). Done: the file exists and make contract-check passes for sleeping_bag.

Size: ~60k tokens.
Covers: sleeping_bag, sleep_bag_checks, sleep_bag_spawn_position, sleep_bag_isinbed_patch, sleep_bag_render
Read first: spec sleeping_bag
Java: openblocks.common.item.ItemSleepingBag#func_77659_a, openblocks.common.item.ItemSleepingBag#onArmorTick, openblocks.common.item.ItemSleepingBag#canPlayerSleep, openblocks.common.item.ItemSleepingBag#getOutOfSleepingBag, openblocks.common.item.ItemSleepingBag#sleepSafe
Files: planning/mods/openblocks.contract/sleeping_bag.json

## Comments

### 2026-12-30T01:03:15Z · @test-smith

[test-smith] done: Writer A contract for sleeping_bag written: iron chest armour item (armour 6, durability 240, chest model and texture in java text), three features (checks, spawn/position, render), 19 scenarios covering every outlined attribute that a step can measure. contract-check reports only the normal 'missing -> content-author in the contract, not in the port'.
Files: D:/Programming/rekkit/.claude/worktrees/openblocks/planning/mods/openblocks.contract/sleeping_bag.json
Result (writer A, test-smith). Java read: ItemSleepingBag (func_77659_a, onArmorTick, canPlayerSleep, vanillaCanSleep, findDefaultChatComponent, isSolidEnough, isNotSuffocating, tryReturnToSlot, getOutOfSleepingBag, store/restore Spawn and Position), ModelSleepingBag, SleepingBagRenderHandler, SleepingBagUseEvent.defaultCanSleep, Items registration (sleepingBag, textureName sleepingbag). Jar lang: oh_no_ground 'You want to sleep on THAT!?'. Vanilla 1.7.10 bed texts used for tile.bed.noSleep ('You can only sleep at night.') and tile.bed.notSafe ('You may not rest now, there are monsters nearby.'): not in the openblocks jar, so the regex matches only 'only sleep at night' and 'monsters nearby'. Durability 240 and armour 6 are the iron chest values of vanilla ArmorMaterial (not in the Java text). Recipe: NOT verified in Java (java-outline finds no recipe class for the bag); the shaped grid 'cc ' / 'www' / 'ccw' is taken from the outline; the scenarios test it with red and blue carpet and white and black wool. Untested (no step can reach them, named for the report): creative tab and render index (level 1 part); 'no message for no sky' (the overworld plot has sky; no step changes dimension); 'refuses when asleep or dead, silently' (the tick never asks while asleep, so no step can ask); the Forge event results ALLOW/DENY and the engine mapping (no step); the other-player height offset 1.7 (one player per plot, no second player); the isInBed class patch and sleeping_bag_broken branch (outline says no port, a horizon gap). Assumed step names that the builder must confirm in the live run: the state key 'sleeping' in {"state": "sleeping"} (the steps list only health, position.1, on_ground); the data path 'respawn' for the player's spawn (26.x); 'SelectedItem' and 'equipment.chest' in data get. Sound: none in the Java; the bag plays no sound of its own. The recipe scenarios use the crafter-over-chest pattern from the steps file. The night skip scenario sets gamerule doDaylightCycle true and puts it back to false at its end. Writer A did not open or search the contract_b folder.

## Resolution

### 2026-12-30T01:03:16Z · @conductor

Writer A contract for sleeping_bag written: iron chest armour item (armour 6, durability 240, chest model and texture in java text), three features (checks, spawn/position, render), 19 scenarios cover
