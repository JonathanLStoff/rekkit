---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-2-2
labels:
- key:entities-tests-shots-b
- mod:balkons_weaponmod
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Contracts (B): bullet, pellets, bolt, dart

Write balkons_weaponmod.contract_b/<name>.json for each covered id: every outline attribute with a scenario at its level, expectations from the numbers in the spec. Shoot from dispensers first (they need no aim: 2.20 has their speeds), and by hand for pick-up. Aim at an iron golem on stone and compare its health; a bullet hits for 24 or 25 at close range, a bolt for up to 20 from a dispenser (speed 5). Ricochet: a stone wall against a dirt wall, then count the stuck entities. crossbow_bolt.json also has the item of that name: write `for` on the scenarios and leave the item's fields (sprite, max_stack, use) to the items pass. Done: every outline attribute of these ids has a scenario at its level.

Size: ~150k tokens.
Covers: musket_bullet, blunder_shot, crossbow_bolt, blowgun_dart, projectiles
Read first: spec Projectile flight, Projectile pick-up and saving, Musket bullet entity, Blunderbuss shot entity, Crossbow bolt entity, Blowgun dart entity, 2.20 Dispensers fire ammunition
Files: planning/mods/balkons_weaponmod.contract_b/musket_bullet.json, planning/mods/balkons_weaponmod.contract_b/blunder_shot.json, planning/mods/balkons_weaponmod.contract_b/crossbow_bolt.json, planning/mods/balkons_weaponmod.contract_b/blowgun_dart.json, planning/mods/balkons_weaponmod.contract_b/projectiles.json

## Comments

### 2026-12-30T02:13:02Z · @test-smith

[test-smith] partial: In progress: no contract file written yet; waiting for the Java reader leaf.
Interim report, to be replaced when the slice ends.

### 2026-12-30T02:16:18Z · @test-smith

[test-smith] done: Writer B contracts: musket_bullet 16 scenarios, blunder_shot 15 scenarios, crossbow_bolt 17 scenarios, blowgun_dart 10 scenarios, projectiles 9 scenarios. Every outline attribute of these ids is covered at its level. Nothing was played: the port has no such entities yet.
Files: planning/mods/balkons_weaponmod.contract_b/musket_bullet.json, planning/mods/balkons_weaponmod.contract_b/blunder_shot.json, planning/mods/balkons_weaponmod.contract_b/crossbow_bolt.json, planning/mods/balkons_weaponmod.contract_b/blowgun_dart.json, planning/mods/balkons_weaponmod.contract_b/projectiles.json
Checked with contract_check on a temporary outline holding only these five B files: no file-shape problem. contract-check on the real contract stays at 225. contract-compare, build and game not run. Generator: target/fleet/scratch/balkons-weaponmod-contracts-2/gen.py. Scenarios tag earlier shots bw_old because /kill does not remove general entities, and need the entities to keep vanilla Pos, Motion, Rotation and Tags. The reload timing used to load the guns by hand follows the Java's 40/20/20/10 ticks. Hand-shot scenarios use the mod's own crossbow item, so they depend on the open spear/crossbow question. The photo scenarios need a drawn run. Pixel thresholds are estimates.

## Resolution

### 2026-12-30T02:16:18Z · @conductor

Writer B contracts: musket_bullet 16 scenarios, blunder_shot 15 scenarios, crossbow_bolt 17 scenarios, blowgun_dart 10 scenarios, projectiles 9 scenarios. Every outline attribute of these ids is cover
