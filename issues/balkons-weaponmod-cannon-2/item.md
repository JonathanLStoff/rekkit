---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-cannon-ride
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-cannon', '@balkons-weaponmod-dynamite', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Cannon seat, aiming, firing and the ball

seat.rs: the hidden seat 0.85 behind the middle that follows the cannon, one rider, thrown off when it falls or breaks; no seat is left when the rider goes or the chunk unloads. The cannon turns with the rider. player_input's jump fires for a rider only. cannon_ball.rs: the ball on projectile.rs, its crater through blast.rs, its cube renderer, and `shoot_ball(place, heading, speed, spread)` for the dispenser. The shot's sounds and smoke go to everyone near. Done: the cannon's riding and shooting scenarios and the ball's pass.

Size: ~170k tokens.
Covers: cannon, cannon_ball
Read first: spec Cannon: riding and aiming, Cannon: loading and firing, Cannon ball entity, Entities on Horizon
Java: WM_EntityCannon#i_, WM_EntityCannonBall#onGroundHit
Files: mods/balkons_weaponmod/hooks/src/entities/seat.rs, mods/balkons_weaponmod/hooks/src/entities/cannon_ball.rs, mods/balkons_weaponmod/hooks/src/entities/cannon.rs

## Comments

### 2026-12-30T08:24:01Z · @hook-engineer

[hook-engineer] done: Cannon seat, aiming, firing and the ball are written. Clippy, contract-check and check-mods pass; no scenario has been played and make agent-gate was not run (as ordered).
Files: mods/balkons_weaponmod/hooks/src/entities/seat.rs, mods/balkons_weaponmod/hooks/src/entities/cannon_ball.rs, mods/balkons_weaponmod/hooks/src/entities/cannon.rs, mods/balkons_weaponmod/hooks/src/entities/projectile.rs, mods/balkons_weaponmod/hooks/src/entities/mod.rs, mods/balkons_weaponmod/hooks/src/lib.rs, planning/mods/balkons_weaponmod.contract/cannon.json
Decisions:
The seat is an invisible marker armor stand (as rustbm's railgun), not an interaction: it has no box, so nobody can click or hit it.
A seat that comes back with a chunk or a returning player is kept out as it joins, so after a relog the player stands beside the cannon; the load is saved with the cannon.
Getting off, by any way, puts the rider on top of the cannon, or inside its foot space when there is no headroom. A rider who was teleported away is left alone.
With a wall behind the cannon the seat moves closer, so the rider is not inside the wall (the original did not).
The ball never hits its shooter, and its blast spares the shooter and the cannon they ride. The 2 damage of a shot still counts on the cannon.
Jump held while loading ends fires that one ball. Held before getting on, it does not count until pressed again.
With cannon = false a placed cannon can be ridden but neither loads nor fires; its load stays.
A ball shot in creative cannot be picked up under water, like the mod's other projectiles.
A broken cannon always gives back its ball and powder (the original lost them by chance on a hit above 10 damage). As the contract says, a hard hit still gives materials instead of the cannon, and above 10 damage each material drops only by chance.
Contract change: 'a right-click gets on the cannon and another gets off' looked 90 down; from 0.85 behind that ray misses the 1.5 wide cannon by 0.1, so it now looks 60 down.
For the dispenser bead: cannon_ball::shoot_ball(host, level, place, heading, speed, spread) -> Option<EntityRef>; sounds stay in dispense::Dispense::sounds.
Engine gaps: the ball's shadow (already in planning/horizon-gaps.md). Not checked in game: that the 10 degree view kick reaches the client.

## Resolution

### 2026-12-30T08:24:01Z · @conductor

Cannon seat, aiming, firing and the ball are written. Clippy, contract-check and check-mods pass; no scenario has been played and make agent-gate was not run (as ordered).
