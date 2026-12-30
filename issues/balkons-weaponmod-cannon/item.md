---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-cannon
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-entity-2', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Cannon body: loading, damage, drops, movement

The cannon on cannon.rs of the domain crate: place it with `place_cannon` (items pass), load by right-click (entity_interact), fall, clear snow, take hits (attack_entity, our projectiles, projectile_impact, explosion_detonate, lightning), break and drop. State saved: loaded, loading and its timer, powered; synced: powered, pitch, rocking. First try which hits reach a general entity, and report those that do not as `horizon:` follow_ups. `hit(entity, amount, source)` is shared with the dummy. Done: the cannon's loading, damage, fall and reload scenarios pass.

Size: ~170k tokens.
Covers: cannon
Read first: spec Cannon: loading and firing, Cannon: damage, drops and movement, Entities on Horizon
Java: WM_EntityCannon#c, WM_EntityCannon#handleReloadTime
Files: mods/balkons_weaponmod/hooks/src/entities/cannon.rs

## Comments

### 2026-12-30T03:32:19Z · @hook-engineer

[hook-engineer] done: Cannon body wired: loading (saved mid-load), damage, drops, fall, snow, pushing, fire/lava, synced look; hits by melee, our projectiles, explosions and lightning, shared with the dummy. Compiles, clippy clean, never played.
Files: mods/balkons_weaponmod/hooks/src/entities/cannon.rs, mods/balkons_weaponmod/hooks/src/entities/seat.rs, mods/balkons_weaponmod/hooks/src/lib.rs, planning/horizon-gaps.md
Outside the brief's one file: lib.rs (forwards entity_interact, attack_entity, lightning_strike, explosion_prime, explosion_detonate, render state) and seat.rs (stubs rider/sit/throw_off, for balkons-weaponmod-cannon-2). Until cannon-2 fills them a click that does not load does nothing, and all riding/shooting scenarios fail. For cannon-2: cannon::state/set_state, cannon::rng, cannon::hit(host, entity, SHOT_DAMAGE, false, false); the tick already takes the rider's yaw and pitch and throws him off when falling. For models: cannon::Look::of(&values) (powered, yaw, pitch, hit_at game time, rock_side, damage). For the dummy: melee, blasts and lightning already call dummy::struck(host, entity, amount, attacker), attacker None for blasts and lightning. For placing: cannon::place_cannon(host, level, foot, yaw). Not reaching the cannon: vanilla projectiles, cactus, mob melee, other mods' entity_hurt and /damage. Fire and lava are read by block at the four corner cells only. Lightning uses lightning_strike, asked before the bolt exists, so a visual-only bolt or one cancelled by a later mod still damages. Contract-check 54 problems, was 71 (other tickets' content work may account for the drop).

## Resolution

### 2026-12-30T03:32:19Z · @conductor

Cannon body wired: loading (saved mid-load), damage, drops, fall, snow, pushing, fire/lava, synced look; hits by melee, our projectiles, explosions and lightning, shared with the dummy. Compiles, clip
