---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: the vacuum hopper takes the cannon's falling items

## Description

TileEntityVacuumHopper#func_82704_a selects an EntityItemProjectile while its motionY is below 0.01 (it is an EntityItem): a falling item of the cannon is pulled and collected in the air. The port's hopper skips it until it has landed (hooks/src/machines/vacuumhopper.rs draw_in; the flying item is hooks/src/world/projectile.rs). Done: a scenario with a falling flying item over a hopper that hangs above a gap (it never lands) finds the item in the hopper, once; one still rising is left alone.

## Comments

### 2026-12-30T22:42:14Z · @domain-builder

[domain-builder] done: The vacuum hopper takes the cannon's flying items: pulled while motionY is below 0.01, taken at any speed when they touch the block.
Files: mods/openblocks/hooks/src/world/projectile.rs, mods/openblocks/hooks/src/machines/vacuumhopper.rs, mods/openblocks/src/machines/vacuumhopper_pull.rs
Played on build native-050b304-64541d090d4b, whose machine sources were compared with the tree and are the same. Passed: aa1 (caught in the air, 150 items between two hoppers arrive once, nearly full takes 2 of 5, a real cannon shot of 16), aa2 (not pulled while rising, pulled when falling). The cannon scenario has a wall, so an item that landed first would pass it too; the others prove the catch in the air. Rules: TileEntityVacuumHopper 93-104 and 209-222. The five scenarios lie in zz_autoanvil.json and belong into vacuumhopper.json. Older hopper scenarios passed again in aa3.

## Resolution

### 2026-12-30T22:42:14Z · @conductor

The vacuum hopper takes the cannon's flying items: pulled while motionY is below 0.01, taken at any speed when they touch the block.
