---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-shots
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-entity-2', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Musket bullet, blunderbuss pellets, crossbow bolt and dart

The four kinds on projectile.rs's trait: hits, effects, ricochet, trails, and their renderers with planes.rs. Export `shoot_bullet`, `shoot_pellets` (ten), `shoot_bolt`, `shoot_dart` taking a shooter or a place and heading, with speed and spread, for the guns and the dispenser (items pass). The iron ricochet stays at the hit point; the pellet's start is saved; the tracer is drawn relative to the camera. Done: the scenarios of the four pass once the guns or the dispenser shoot them.

Size: ~150k tokens.
Covers: musket_bullet, blunder_shot, crossbow_bolt, blowgun_dart
Read first: spec Musket bullet entity, Blunderbuss shot entity, Crossbow bolt entity, Blowgun dart entity, Entities on Horizon
Java: WM_EntityMusketBullet#onGroundHit, WM_RenderBlunderShot#func_154_a
Files: mods/balkons_weaponmod/hooks/src/entities/shots.rs

## Comments

### 2026-12-30T07:43:57Z · @hook-engineer

[hook-engineer] done: Musket bullet, ten blunderbuss pellets, crossbow bolt and blowgun dart: rules, fire_*/dispense_* entries and renderers with the pellet tracer. Compiles and passes the static checks; never played.
Files: mods/balkons_weaponmod/hooks/src/entities/shots.rs, mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/hooks/src/entities/thrown.rs
HOOKS: entity parts for musket_bullet, blunder_shot, crossbow_bolt, blowgun_dart on projectile.rs (bolt adds one arrow to the body it hits, dart gives Poison I and Slowness I for 160 ticks, both only when the damage is taken; stuck bullet smokes 1 tick in 4); submit_custom_geometry draws the pellet tracer as a 1 px world line. For the gun tickets, in entities::shots: fire_bullet(host, player, aimed_ticks), fire_bolt(host, player, aimed_ticks), fire_dart(host, player, drawn_ticks) -> Option<EntityRef>; fire_pellets(host, player) -> usize. fire_dart returns None under 3 ticks: keep the dart and the loaded state then. fire_* mark the shot as not a player's in creative; they use no ammunition and play no firing sound, kick or wear. For the dispenser ticket: dispense_bullet, dispense_bolt, dispense_dart(host, level, place, facing) -> Option<EntityRef>; dispense_pellets(...) -> usize; facing is any of the six directions; no sound. register_javelin_item is called from thrown::register. GAPS: none new. CHECK: clippy, fmt, contract-check, check-mods, agent-gate pass.

## Resolution

### 2026-12-30T07:43:57Z · @conductor

Musket bullet, ten blunderbuss pellets, crossbow bolt and blowgun dart: rules, fire_*/dispense_* entries and renderers with the pellet tracer. Compiles and passes the static checks; never played.
