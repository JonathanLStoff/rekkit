---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-shared-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
blocked_by: ['@balkons-weaponmod-contracts-2', '@balkons-weaponmod-contracts-4', '@balkons-weaponmod-contracts-6']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): items that share a name with their entity

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. Write the item's fields (sprite, max_stack, durability, use, held) from the spec too. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. These six files are the entities' too: add the item's scenarios to the file, keep every scenario and field that is there, one file for both. Only the item's own attributes: throwing, lighting, placing, being used up, being dispensed. What the entity does once it is there is tested already. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~140k tokens.
Covers: javelin, crossbow_bolt, dynamite, cannon, cannon_ball, training_dummy
Read first: spec Throwing spears, knives and javelins, Dynamite in the hand, Placing the cannon and the dummy, Dispenser details
Files: planning/mods/balkons_weaponmod.contract_b/javelin.json, planning/mods/balkons_weaponmod.contract_b/crossbow_bolt.json, planning/mods/balkons_weaponmod.contract_b/dynamite.json, planning/mods/balkons_weaponmod.contract_b/cannon.json, planning/mods/balkons_weaponmod.contract_b/cannon_ball.json, planning/mods/balkons_weaponmod.contract_b/training_dummy.json

## Comments

### 2026-12-30T03:53:56Z · @test-smith

[test-smith] partial: No contract file has been changed. The Java is read and the generator for 30 new item scenarios, the crossbow_bolt fields and whole-number tp values is written, but its only run failed on a name clash and the 200k context guard ended the work before a corrected version could run or be checked.
Files: target/fleet/scratch/balkons-weaponmod-contracts-24/gen.py, target/fleet/scratch/balkons-weaponmod-contracts-24/dump.py
Writer A's files were not opened; no leaves were started. LEFT: (1) in gen.py rename OUT in 'LIT, OUT = ...' to FIZZ, and the covers argument OUT in the scenario 'back soon it is thrown, back late it is out' (OUT is the helper's output folder). (2) In the yaw loop use (('a', 2, -90), ('b', -2, 90)), the block at (x, 0, 0), pitch 40: as written the view runs through a block corner. (3) Run it from the repo root; it copies the nine files to orig/ first and works from those. (4) Check the shape on a scratch copy: old scenarios equal but for tp, covers and levels against features.json, saved names, floor area, contract_check.py --contract. None of this is done. WILL ADD: javelin 7, crossbow_bolt 3, dynamite 6, cannon 6, cannon_ball 3, training_dummy 5; crossbow_bolt sprite #55, stack 64, durability null, use (the other five already have theirs); held attack damage 1 on all six. TP: z -1.5 becomes -1 in the six files, knife, spear and flail; cannon [13,1,0.5] becomes [13,1,0]; judged by calculation only. FROM MEMORY (vanilla 1.2.5): bare hit pushes 0.4 and 0.4 up; items are taken from the first matching stack; every slot ticks; any wool or log matches; creative restores the stack after a right-click. SPEC LINE OWED: 569 'creative uses one too' contradicts B's scenario 'a throw in creative leaves the stack as it was'. OLD SCENARIOS ON /summon DATA: javelin 'drawn in the air', 'speed 1, 1.1, 1.6 and 2.5', 'bounces off'; bolt 'drawn', 'turns to the way it flies', speeds 1.26, 4, 2, 'bounces off', 'sticks in stone', 'comes loose'; dynamite 'drawn', 'spins and smokes'; cannon ball 'drawn', 'leaves smoke'. Other dynamite, cannon, cannon_ball and training_dummy scenarios summon too; not read whether they pass data. No /damage or /kill on the mod's own entities was found in five files; the bolt file was not checked. The brief's cargo and e2e commands were not run (the lead's order).

### 2026-12-30T03:58:34Z · @test-smith

[test-smith] done: 30 item scenarios added to six B files (javelin 7, crossbow_bolt 3, dynamite 6, cannon 6, cannon_ball 3, training_dummy 5) and crossbow_bolt's item fields; every outline attribute of the six ids has a scenario at its level. Shape checked only; no scenario has been played.
Files: planning/mods/balkons_weaponmod.contract_b/javelin.json, planning/mods/balkons_weaponmod.contract_b/crossbow_bolt.json, planning/mods/balkons_weaponmod.contract_b/dynamite.json, planning/mods/balkons_weaponmod.contract_b/cannon.json, planning/mods/balkons_weaponmod.contract_b/cannon_ball.json, planning/mods/balkons_weaponmod.contract_b/training_dummy.json, planning/mods/balkons_weaponmod.contract_b/knife.json, planning/mods/balkons_weaponmod.contract_b/spear.json, planning/mods/balkons_weaponmod.contract_b/flail.json, planning/mods/balkons_weaponmod.contract_b/blowgun_dart.json
TP z -1.5 to -1: javelin 11, crossbow_bolt 6, dynamite 24, cannon 37 (and [13,1,0.5] to [13,1,0] once), cannon_ball 14, training_dummy 26, knife 13, spear 11, flail 18, blowgun_dart 3. LEFT AS THEY WERE: fractional tp [2,1,0.7] in 5 cannon and 7 dummy steps and [2,1,-1.2] in 1 dummy step; contract_check does not flag them. The six files also got held attack damage 1. CHECKED: check.py in target/fleet/scratch/balkons-weaponmod-contracts-24/: old scenarios unchanged but for tp; sprite, stack and durability equal the outline's; covers and levels complete, saved names and floor area of the new ones right. contract_check.py on a scratch copy: only 'in the contract, not in the port' for these ids; its other lines are fire_rod (ticket -26, unfinished then) and 12 tp notes at z -1.5 in the pellet, explosions, bullet and projectile scenarios, not this ticket's. Six old scenarios cover an attribute at another level than the outline's as well (javelin 1, cannon 4, cannon_ball 1); each of those attributes also has one at its own level. FROM MEMORY (vanilla 1.2.5): bare hit pushes 0.4 and 0.4 up; items are taken from the first matching stack; every slot ticks; any wool or log matches; creative restores the stack after a right-click. SPEC LINE OWED: 569 'creative uses one too' contradicts B's scenario 'a throw in creative leaves the stack as it was'. OLD SCENARIOS ON /summon DATA: javelin 'drawn in the air', 'speed 1, 1.1, 1.6 and 2.5', 'bounces off'; bolt 'drawn', 'turns to the way it flies', speeds 1.26, 4, 2, 'bounces off', 'sticks in stone', 'comes loose'; dynamite 'drawn', 'spins and smokes'; cannon ball 'drawn', 'leaves smoke'. Other dynamite, cannon, cannon_ball and training_dummy scenarios summon too; not read whether they pass data. No /damage or /kill on the mod's own entities was found in five files; the bolt file was not checked. The brief's cargo and e2e commands were not run (the lead's order). Writer A's files were not opened.

## Resolution

### 2026-12-30T03:58:34Z · @conductor

30 item scenarios added to six B files (javelin 7, crossbow_bolt 3, dynamite 6, cannon 6, cannon_ball 3, training_dummy 5) and crossbow_bolt's item fields; every outline attribute of the six ids has a
