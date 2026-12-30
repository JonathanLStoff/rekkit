---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:entities-tests-shots-a
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (A): bullet, pellets, bolt, dart

Write balkons_weaponmod.contract/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec. Shoot from dispensers first (they need no aim: 2.20 has their speeds), and by hand for pick-up. Aim at an iron golem on stone and compare its health; a bullet hits for 24 or 25 at close range, a bolt for up to 20 from a dispenser (speed 5). Ricochet: a stone wall against a dirt wall, then count the stuck entities. crossbow_bolt.json also has the item of that name: write `for` on the scenarios and leave the item's fields (sprite, max_stack, use) to the items pass. Done: every outline attribute of these ids has a scenario at its level. Files that are already there hold an item's fields of the same id (sprite, max_stack, use): keep them.

Size: ~150k tokens.
Covers: musket_bullet, blunder_shot, crossbow_bolt, blowgun_dart, projectiles
Read first: spec Projectile flight, Projectile pick-up and saving, Musket bullet entity, Blunderbuss shot entity, Crossbow bolt entity, Blowgun dart entity, 2.20 Dispensers fire ammunition
Files: planning/mods/balkons_weaponmod.contract/musket_bullet.json, planning/mods/balkons_weaponmod.contract/blunder_shot.json, planning/mods/balkons_weaponmod.contract/crossbow_bolt.json, planning/mods/balkons_weaponmod.contract/blowgun_dart.json, planning/mods/balkons_weaponmod.contract/projectiles.json

## Comments

### 2026-12-30T02:08:57Z · @test-smith

[test-smith] done: Writer A's contracts of the bullet, pellets, bolt, dart and projectile base: 54 scenarios, every outline attribute covered at its level.
Files: planning/mods/balkons_weaponmod.contract/musket_bullet.json, planning/mods/balkons_weaponmod.contract/blunder_shot.json, planning/mods/balkons_weaponmod.contract/crossbow_bolt.json, planning/mods/balkons_weaponmod.contract/blowgun_dart.json, planning/mods/balkons_weaponmod.contract/projectiles.json
TESTS: 54 scenarios, none played (no port yet). E2E: dry run OK. contract-check: 225 problems before and after, none of the file-shape kind. contract_b was not opened. UNTESTED: the bullet's 'at least 1' and the pellet's 'at least 1' floors (need some 96 and 24 blocks of flight; the pellet is gone by then); sounds; the arrow left in the body; what the drawings look like (photos only prove something is drawn, their pixel thresholds are estimates). OPEN QUESTION: scenarios that fire the crossbow use balkons_weaponmod:crossbow and crossbow_bolt; a renamed id changes them, no expectation depends on how vanilla's crossbow is settled. Generator: target/fleet/scratch/balkons-weaponmod-contracts/gen.py.

## Resolution

### 2026-12-30T02:08:57Z · @conductor

Writer A's contracts of the bullet, pellets, bolt, dart and projectile base: 54 scenarios, every outline attribute covered at its level.
