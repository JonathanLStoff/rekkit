---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-flail
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-entity-2', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4']
---

# balkons_weaponmod: Flail ball, tether and chain

The ball on projectile.rs with tether.rs: thrown by `throw_flail(owner, material)`, one a player, gone when the owner changes item, leaves or dies. The owner and material are in a synced attachment for the renderer. `is_out(player)` tells the item its icon (items pass). Draw the ball, its tint and the 16-piece chain; first-person hand only for the owner's own view. Done: the flail's scenarios pass once the item throws it.

Size: ~160k tokens.
Covers: flail
Read first: spec Flail ball entity, Flail ball and chain drawing, Entities on Horizon
Java: WM_EntityFlail#J_, WM_EntityFlail#returnToOwner, WM_RenderFlail#func_154_a
Files: mods/balkons_weaponmod/hooks/src/entities/flail.rs
