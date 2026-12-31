---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:other-tests-shared-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
blocked_by: ['@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-5']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): items that share a name with their entity

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec, never from a port. The file has the item's fields (sprite, stack, durability, use, held) from the Java already: keep them and add the scenarios. Write only the attributes of the outline entry you cover; one scenario may be `for` several of these ids. These six files are the entities' too: add the item's scenarios to the file, keep every scenario and field that is there, one file for both. Only the item's own attributes: throwing, lighting, placing, being used up, being dispensed. What the entity does once it is there is tested already. Done: every outline attribute these ids have as items and features has a scenario at its level.

Size: ~140k tokens.
Covers: javelin, crossbow_bolt, dynamite, cannon, cannon_ball, training_dummy
Read first: spec Throwing spears, knives and javelins, Dynamite in the hand, Placing the cannon and the dummy, Dispenser details
Files: planning/mods/balkons_weaponmod.contract/javelin.json, planning/mods/balkons_weaponmod.contract/crossbow_bolt.json, planning/mods/balkons_weaponmod.contract/dynamite.json, planning/mods/balkons_weaponmod.contract/cannon.json, planning/mods/balkons_weaponmod.contract/cannon_ball.json, planning/mods/balkons_weaponmod.contract/training_dummy.json

## Comments

### 2026-12-30T03:39:30Z · @test-smith

[test-smith] done: Every item attribute of the six ids already had a scenario; checked them and the fields against the Java and added 33 for what was untested: javelin +9, dynamite +7, cannon +8, cannon_ball +2, training_dummy +7, crossbow_bolt +0 (its 6 item scenarios are in crossbow.json). Every older field and scenario is unchanged. contract-check 51 before and after, 48 'in the contract, not in the port' and 3 for fire_rod's missing scenarios (not this ticket's).
Files: planning/mods/balkons_weaponmod.contract/javelin.json, planning/mods/balkons_weaponmod.contract/dynamite.json, planning/mods/balkons_weaponmod.contract/cannon.json, planning/mods/balkons_weaponmod.contract/cannon_ball.json, planning/mods/balkons_weaponmod.contract/training_dummy.json
Not played: there is no port yet. All numbers are from the Java (WM_ItemJavelin, WM_ItemDynamite, WM_ItemCannon, WM_ItemDummy, WM_EntityDynamite and WM_EntityCannon constructors, WM_EnumWeapon NONE, mod_WeaponMod#dispenseEntity and #registerWeapons). From the spec's fixes and not the Java: lit dynamite moved to a chest is out; a family that is off keeps its item without a use and a dispenser drops it. Not tested, unclear in the spec: a click with a second dynamite stack while the first is lit (the original throws one, since 'lit' is on the item; with the port's per-stack fix it would light the second). Entity cleanup by /kill has no effect today (horizon-kill-general), so dynamite scenarios wait for the fuse to end. Generator: target/fleet/scratch/balkons-weaponmod-contracts-23/gen.py. Spec line owed: 'Dynamite entity' says dynamite thrown by a player and lying still can be picked up; the Java never marks it as a player's, so it cannot (the outline's attribute of the same meaning is wrong too).

## Resolution

### 2026-12-30T03:39:31Z · @conductor

Every item attribute of the six ids already had a scenario; checked them and the fields against the Java and added 33 for what was untested: javelin +9, dynamite +7, cannon +8, cannon_ball +2, trainin
