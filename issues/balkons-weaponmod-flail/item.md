---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-flail
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-entity-2', '@balkons-weaponmod-entity-3', '@balkons-weaponmod-contracts-3', '@balkons-weaponmod-contracts-4']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Flail ball, tether and chain

The ball on projectile.rs with tether.rs: thrown by `throw_flail(owner, material)`, one a player, gone when the owner changes item, leaves or dies. The owner and material are in a synced attachment for the renderer. `is_out(player)` tells the item its icon (items pass). Draw the ball, its tint and the 16-piece chain; first-person hand only for the owner's own view. Done: the flail's scenarios pass once the item throws it.

Size: ~160k tokens.
Covers: flail
Read first: spec Flail ball entity, Flail ball and chain drawing, Entities on Horizon
Java: WM_EntityFlail#J_, WM_EntityFlail#returnToOwner, WM_RenderFlail#func_154_a
Files: mods/balkons_weaponmod/hooks/src/entities/flail.rs

## Comments

### 2026-12-30T07:49:57Z · @hook-engineer

[hook-engineer] done: The flail item throws a tethered ball: one a player, 1 wear a throw (it breaks only past the maximum and then no ball leaves), damage by flail_damage as the owner's melee attack, let go in the ball's own tick when the owner holds no flail of that kind, dies, leaves or changes world; never saved. Ball with tint, 16-piece chain and the flail_out icon are drawn. Hooks clippy, contract-check and check-mods pass; nothing was run in the game.
Files: mods/balkons_weaponmod/hooks/src/entities/flail.rs, mods/balkons_weaponmod/hooks/src/entities/blast.rs, mods/balkons_weaponmod/hooks/src/entities/projectile.rs, mods/balkons_weaponmod/hooks/src/lib.rs, planning/horizon-gaps.md
UNTESTED in the game (no native build, no harness, agent-gate not run, as ordered). Decisions: a flail of the ball's kind in either hand keeps the ball; creative throws cost no wear; a click takes the old ball back before the wear, also when that click breaks the flail. Damage types: every shot goes through projectile.rs hurt(); it uses ferris_weaponry:weapon, which exists in content/data/balkons_weaponmod/damage_type/weapon.json, and the flail uses minecraft:player_attack / mob_attack, so the unregistered-type fault is not in this mod. blast.rs setting() still answers true for every name, so the contract's 'flail setting off' scenario cannot pass until settings are read; the flail already asks for 'flail'. Limits: the chain's hand end does not follow the arm swing; the icon matches by item and wear, so an identical flail elsewhere shows the handle too. No domain function was needed.

## Resolution

### 2026-12-30T07:49:57Z · @conductor

The flail item throws a tethered ball: one a player, 1 wear a throw (it breaks only past the maximum and then no ball leaves), damage by flail_damage as the owner's melee attack, let go in the ball's
