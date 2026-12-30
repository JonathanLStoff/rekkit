---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-dynamite
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-entity-2', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Dynamite and the mod's explosion

blast.rs: `blast(level, source, centre, power, breaks_blocks)` on level_explode, for dynamite and the cannon ball. dynamite.rs: fuse, bounce, water, pick-up, saving, renderer, and `throw_dynamite(shooter or place, heading, fuse)` for the items pass. The setting is read through one function that answers on until the settings file is ported (other pass). Done: dynamite's scenarios pass once the item or dispenser throws it.

Size: ~110k tokens.
Covers: dynamite, explosions_knockback
Read first: spec Dynamite entity, Mod explosion, Entities on Horizon, 2.21 Settings file
Java: WM_EntityDynamite#J_, WM_EntityDynamite#onGroundHit
Files: mods/balkons_weaponmod/hooks/src/entities/dynamite.rs, mods/balkons_weaponmod/hooks/src/entities/blast.rs

## Comments

### 2026-12-30T04:03:20Z · @hook-engineer

[hook-engineer] done: Thrown dynamite burns, is put out by water, bounces, explodes with power 2 and is drawn; blast.rs is the one entry for the mod's explosions. Compiles, clippy clean, check-mods and agent-gate pass; contract-check still 18 (items of other tickets). Not played in the game.
Files: mods/balkons_weaponmod/hooks/src/entities/blast.rs, mods/balkons_weaponmod/hooks/src/entities/dynamite.rs, planning/horizon-gaps.md
API: blast::explode(host, level, source: EntityRef, blast: flight::Blast, breaks_blocks: bool) -> bool (no fire, ever); blast::setting(name) answers true until the settings file is ported, names blast::DYNAMITE_BREAKS_BLOCKS and CANNON_BREAKS_BLOCKS; dynamite::throw_dynamite(host, thrower: EntityRef, fuse: Fuse); dynamite::dispense_dynamite(host, level, place, facing: V3). The cannon and dummy hear the blast by the existing explosion_detonate hook, so no direct call is made. A stick without a fuse (/summon) gets 20 to 49 ticks, as the original's constructor. No change to lib.rs, mod.rs or projectile.rs. The dynamite item, its use in the hand and the dispenser hook belong to balkons-weaponmod-dynamite-2, -item-40 and -dispensers. Outline 'can be picked up again' is wrong: never, per the contract. Open for the user, untouched here: a creative throw's cost (contract: one stick) and a click on a second stack while one is lit. Deviation: broken blocks drop by the engine's explosion decay (1 in 2 at power 2), the original drops 3 in 10; the outline allows it.

## Resolution

### 2026-12-30T04:03:20Z · @conductor

Thrown dynamite burns, is put out by water, bounces, explodes with power 2 and is drawn; blast.rs is the one entry for the mod's explosions. Compiles, clippy clean, check-mods and agent-gate pass; con
