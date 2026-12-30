---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-shots
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-entity-2', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2']
---

# balkons_weaponmod: Musket bullet, blunderbuss pellets, crossbow bolt and dart

The four kinds on projectile.rs's trait: hits, effects, ricochet, trails, and their renderers with planes.rs. Export `shoot_bullet`, `shoot_pellets` (ten), `shoot_bolt`, `shoot_dart` taking a shooter or a place and heading, with speed and spread, for the guns and the dispenser (items pass). The iron ricochet stays at the hit point; the pellet's start is saved; the tracer is drawn relative to the camera. Done: the scenarios of the four pass once the guns or the dispenser shoot them.

Size: ~150k tokens.
Covers: musket_bullet, blunder_shot, crossbow_bolt, blowgun_dart
Read first: spec Musket bullet entity, Blunderbuss shot entity, Crossbow bolt entity, Blowgun dart entity, Entities on Horizon
Java: WM_EntityMusketBullet#onGroundHit, WM_RenderBlunderShot#func_154_a
Files: mods/balkons_weaponmod/hooks/src/entities/shots.rs
