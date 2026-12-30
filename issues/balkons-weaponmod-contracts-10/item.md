---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-halberds-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): halberds

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. Stab damage from the table (gold as wood). Read it with the attribute or an attack before and after one right-click. Two halberds of one material: switch one, check the other. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~100k tokens.
Covers: wooden_halberd, stone_halberd, iron_halberd, diamond_halberd, golden_halberd, halberds
Read first: spec Halberd stab mode, Melee: hits, wear and blocking, Melee: mining
Files: planning/mods/balkons_weaponmod.contract_b/wooden_halberd.json, planning/mods/balkons_weaponmod.contract_b/stone_halberd.json, planning/mods/balkons_weaponmod.contract_b/iron_halberd.json, planning/mods/balkons_weaponmod.contract_b/diamond_halberd.json, planning/mods/balkons_weaponmod.contract_b/golden_halberd.json, planning/mods/balkons_weaponmod.contract_b/halberds.json

## Comments

### 2026-12-30T02:43:47Z · @test-smith

[test-smith] done: Writer B contracts for the five halberd items (5 scenarios each) and the halberds feature (9): 34 scenarios, every outline attribute covered. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/wooden_halberd.json, planning/mods/balkons_weaponmod.contract_b/stone_halberd.json, planning/mods/balkons_weaponmod.contract_b/iron_halberd.json, planning/mods/balkons_weaponmod.contract_b/diamond_halberd.json, planning/mods/balkons_weaponmod.contract_b/golden_halberd.json, planning/mods/balkons_weaponmod.contract_b/halberds.json
INDEPENDENCE: writer A's folder, reports and scratch were not opened, listed or searched; the step survey skipped A's folder.
FROM THE JAVA: durability = int(uses * 1.0); damage = int(5 + bonus * 2.0) = 5/7/9/11/5; push 0.6, gold +0.2 = 0.8, upward 0.4 and capped at 0.4 also when sprinting; a hit wears 1, a mined block 2 with no exception for blocks that break at once; mining 1.5 on every block, 15 on cobweb, which it can harvest; stack 1; no reach, swing speed or hurt-time change. Right-click switches with no condition (sneaking, creative, side): damage int(damage * 1.2) = 6/8/10/13/6, push * 0.6 = 0.36 (gold 0.48), mining / 1.5 (1.0, cobweb 10); the second click restores the starting values exactly; no sound, no arm swing, no held use, no wear; the head is drawn turned round. The mode is one field on the item object, shared by every stack and player of that material, never saved. No dispenser branch. Setting halberd=false: the items, names and recipes are not made.
FROM MEMORY (vanilla 1.2.5, not in the tree): uses 59/131/250/1561/32; bonus 0/1/2/3/0; enchantability 15/5/14/10/22; planks of any kind match; an unhandled dispenser item is dropped; a click on a plain block falls through to the item; cobweb's string.
SIDES TAKEN / FLAGS: (1) 'of two of one material only the clicked one stabs' and (2) 'one that stabs still does after saving and coming back' follow the spec's fix (mode on the stack); the original shares the mode and loses it on restart. That it is saved follows from 'on the stack', the spec does not say it in words. (3) 'changes neither reach nor swing speed' follows Q-O4. (4) 'with the halberd setting off a right-click switches nothing' follows the port's rule (registered, no use); the original has no such item then. The recipe and creative tab with the setting off belong to the settings feature.
CAN FAIL WITHOUT A PORT BUG: the photo scenario's pixel limits (at most 150 changed while still, at least 300 when turned) are guesses, and it needs a drawn run. The cobweb limits allow for a few ticks of overhead in the break step.
SETTINGS: weaponmod.halberd. Empty covers, as no outline attribute names them: reach and swing speed (each item), and in halberds a click on a block, relog, setting off, dispenser, turned model. Not tested: enchanting, a sprinting hit, holding right-click down.
Shape: contract_check on a scratch copy gives only 'in the contract, not in the port' for the five items. The brief's cargo and e2e commands were not run, as told.

## Resolution

### 2026-12-30T02:43:47Z · @conductor

Writer B contracts for the five halberd items (5 scenarios each) and the halberds feature (9): 34 scenarios, every outline attribute covered. Shape checked only; no scenario has been played.
