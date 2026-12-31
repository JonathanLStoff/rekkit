---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-base
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-entity', '@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Entity types, the shared projectile tick and the weapon damage type

mod.rs declares the 12 general entities with 6.3's intervals and calls one register function in each of shots.rs, thrown.rs, flail.rs, dynamite.rs, blast.rs, cannon.rs, seat.rs, cannon_ball.rs, dummy.rs and models.rs, made here with empty bodies (their tickets fill them); lib.rs only calls entities::register. projectile.rs: the shared state (shooter, player's, stuck block, shake, counters, stack), the tick in the spec's order on top of flight.rs, pick-up, saving, the guard, and a trait with on_entity_hit, on_ground_hit and trail for the kinds. planes.rs: the crossed-quad drawing with lengths, cap place and tint. Declarations: horizon/crates/horizon-mod-vocab/src/parts/entity_types.rs and src/host/{levels,entities}.rs. First try, before writing the rest: a general entity moved by its part each tick is smooth on the client. Done: the hooks crate builds; a summoned bolt falls, sticks and comes loose.

Size: ~180k tokens.
Covers: projectiles
Read first: spec Projectile flight, Projectile pick-up and saving, Weapon damage source, Entities on Horizon, 6.3 Entities
Java: WM_EntityProjectile#J_, WM_EntityProjectile#onGroundHit
Files: mods/balkons_weaponmod/hooks/src/entities/mod.rs, mods/balkons_weaponmod/hooks/src/entities/projectile.rs, mods/balkons_weaponmod/hooks/src/entities/planes.rs, mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/content/data/balkons_weaponmod/damage_type/weapon.json, mods/balkons_weaponmod/content/data/minecraft/tags/damage_type/is_projectile.json

## Comments

### 2026-12-30T03:21:09Z · @hook-engineer

[hook-engineer] done: The hooks crate compiles, clippy -D warnings is clean, it is formatted and holds no comments. 12 entity types declared, the shared projectile tick, saving, pick-up, guard, crossed planes and the weapon damage type are in. Not tried in the game.
Files: mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/hooks/src/entities/blast.rs, mods/balkons_weaponmod/hooks/src/entities/cannon_ball.rs, mods/balkons_weaponmod/hooks/src/entities/cannon.rs, mods/balkons_weaponmod/hooks/src/entities/dummy.rs, mods/balkons_weaponmod/hooks/src/entities/dynamite.rs, mods/balkons_weaponmod/hooks/src/entities/flail.rs, mods/balkons_weaponmod/hooks/src/entities/mod.rs, mods/balkons_weaponmod/hooks/src/entities/models.rs, mods/balkons_weaponmod/hooks/src/entities/planes.rs, mods/balkons_weaponmod/hooks/src/entities/projectile.rs, mods/balkons_weaponmod/hooks/src/entities/seat.rs, mods/balkons_weaponmod/hooks/src/entities/shots.rs, mods/balkons_weaponmod/hooks/src/entities/thrown.rs, mods/balkons_weaponmod/hooks/Cargo.toml, mods/balkons_weaponmod/content/data/balkons_weaponmod/damage_type/weapon.json, mods/balkons_weaponmod/content/data/minecraft/tags/damage_type/is_projectile.json, planning/horizon-gaps.md, mods/balkons_weaponmod/hooks/Cargo.lock
Left: only the ticket's in-game check (a summoned bolt falls, sticks, moves smoothly); the lead ruled out game runs here. All the code is in. check-mods OK, agent-gate passed. contract-check fails with 71 problems (90 before; this session changed no contract or content, so the drop is not from it): 48 items in the contract but not in the port, 23 attributes or levels without a scenario, all owned by content-author, none in the hooks crate.

## Resolution

### 2026-12-30T03:21:09Z · @conductor

The hooks crate compiles, clippy -D warnings is clean, it is formatted and holds no comments. 12 entity types declared, the shared projectile tick, saving, pick-up, guard, crossed planes and the weapo
