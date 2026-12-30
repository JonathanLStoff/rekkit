---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-flails-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): flails

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. 1 durability a throw, none a hit; one balkons_weaponmod:flail entity out; the second throw still leaves one. The ball's damage and tether are in flail.json of the entities part. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~90k tokens.
Covers: wooden_flail, stone_flail, iron_flail, diamond_flail, golden_flail, flails
Read first: spec Flail item, Melee: hits, wear and blocking
Files: planning/mods/balkons_weaponmod.contract_b/wooden_flail.json, planning/mods/balkons_weaponmod.contract_b/stone_flail.json, planning/mods/balkons_weaponmod.contract_b/iron_flail.json, planning/mods/balkons_weaponmod.contract_b/diamond_flail.json, planning/mods/balkons_weaponmod.contract_b/golden_flail.json, planning/mods/balkons_weaponmod.contract_b/flails.json

## Comments

### 2026-12-30T03:33:44Z · @test-smith

[test-smith] done: Writer B contracts for the five flails (6 scenarios each) and the flails feature (9): 39 scenarios, every outline attribute covered at its level. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/wooden_flail.json, planning/mods/balkons_weaponmod.contract_b/stone_flail.json, planning/mods/balkons_weaponmod.contract_b/iron_flail.json, planning/mods/balkons_weaponmod.contract_b/diamond_flail.json, planning/mods/balkons_weaponmod.contract_b/golden_flail.json, planning/mods/balkons_weaponmod.contract_b/flails.json
INDEPENDENCE: writer A's folder, reports, progress and scratch were not opened, listed or searched.
FROM THE JAVA: durability = uses x 1; damage in the hand 1 for all; the row's push is 0 and gold adds 0.2, and the push runs whenever the sum is not 0, so ONLY THE GOLDEN flail gets the mod's push (it zeroes the target's motion, then 0.2 away and 0.4 up); a hit and a mined block wear 0; speed 1.0 on every block; stack 1; sprites 80-84, 96 for all five while the ball is out; recipe '  O',' XO','X #' (O string, X stick, # material), one flail. Right-click: arm swing, the ball that is out is taken back, 1 durability, and a new ball only if the flail is still there; no held use, so no block. The ball goes when the hand holds another item id. The icon is a field of each item id, so other materials keep theirs. flail=false registers neither the items nor the recipes. The dispenser code does not name flails.
FROM MEMORY (vanilla 1.2.5, not in the tree): uses 59/131/250/1561/32; an item breaks when its wear PASSES the maximum (the throw to exactly the maximum still flies, as in B's flail.json); the bare hand's own push of 0.4 away and 0.4 up, which the four other flails keep; creative gives the wear back; a right-click kept down repeats every 4 ticks; enchantability 15/5/14/10/22 and that the table offers nothing; that an unhandled dispenser item is dropped; that planks of any kind match.
SPEC LINES OWED: line 540 'In hand it hits for 1, with no push and no wear' is wrong on the push: golden 0.2 away and 0.4 up from the mod, the others the hand's own 0.4.
SIDES TAKEN: (1) 'none can be enchanted' and 'neither reach nor swing speed' follow the spec's proposals. (2) the two 'flail off' scenarios follow 'Settings in the port'; the recipe one runs /reload after the switch. (3) the shared item state is fixed as the spec says; with one player the scenarios cannot tell.
SETTINGS: weaponmod.flail.
NOT TESTED: the throw's sound and the arm swing; whether a second flail of the same material in the belt also shows the handle (it does in the original); two players (flail.json has one).
PHOTOS: the icon scenarios compare the left half of the hotbar, so they need a drawn run.
CHECK: contract_check.py on a scratch copy; covers, levels, sprite, stack and durability compared with the outline, and whole tp numbers, by report.py. The brief's cargo and e2e commands were not run (the lead's order).

## Resolution

### 2026-12-30T03:33:44Z · @conductor

Writer B contracts for the five flails (6 scenarios each) and the flails feature (9): 39 scenarios, every outline attribute covered at its level. Shape checked only; no scenario has been played.
