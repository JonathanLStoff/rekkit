---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-cannon-ride
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-cannon', '@balkons-weaponmod-dynamite', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6']
---

# balkons_weaponmod: Cannon seat, aiming, firing and the ball

seat.rs: the hidden seat 0.85 behind the middle that follows the cannon, one rider, thrown off when it falls or breaks; no seat is left when the rider goes or the chunk unloads. The cannon turns with the rider. player_input's jump fires for a rider only. cannon_ball.rs: the ball on projectile.rs, its crater through blast.rs, its cube renderer, and `shoot_ball(place, heading, speed, spread)` for the dispenser. The shot's sounds and smoke go to everyone near. Done: the cannon's riding and shooting scenarios and the ball's pass.

Size: ~170k tokens.
Covers: cannon, cannon_ball
Read first: spec Cannon: riding and aiming, Cannon: loading and firing, Cannon ball entity, Entities on Horizon
Java: WM_EntityCannon#i_, WM_EntityCannonBall#onGroundHit
Files: mods/balkons_weaponmod/hooks/src/entities/seat.rs, mods/balkons_weaponmod/hooks/src/entities/cannon_ball.rs, mods/balkons_weaponmod/hooks/src/entities/cannon.rs
