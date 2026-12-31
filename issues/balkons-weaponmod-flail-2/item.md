---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-flail
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-flail', '@balkons-weaponmod-contracts-17', '@balkons-weaponmod-contracts-18']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Flail item

Right-click: swing, take the player's ball back, 1 durability, throw_flail. The property ferris_weaponry:flail_out from is_out of the player who holds it, in the owner's and others' view. Done: the flails' scenarios pass and those of the entity flail.

Size: ~80k tokens.
Covers: flails, wooden_flail, stone_flail, iron_flail, diamond_flail, golden_flail
Read first: spec Flail item, Flail ball entity
Java: WM_ItemFlail#throwBall
Files: mods/balkons_weaponmod/hooks/src/items/flail.rs

## Comments

### 2026-12-30T09:04:37Z · @hook-engineer

[hook-engineer] done: The flail item now lives in items/flail.rs. Click, take-back, wear, break, sound, chain, icon and pull-back already existed in entities/flail.rs; the item half was moved, and two faults fixed. Clippy, contract-check and check-mods are clean; nothing was played.
Files: mods/balkons_weaponmod/hooks/src/items/flail.rs, mods/balkons_weaponmod/hooks/src/items/mod.rs, mods/balkons_weaponmod/hooks/src/items/melee.rs, mods/balkons_weaponmod/hooks/src/entities/flail.rs, mods/balkons_weaponmod/hooks/src/entities/projectile.rs, mods/balkons_weaponmod/hooks/src/entities/blast.rs
ALREADY THERE: ball entity, tether, chain, flail_out property, use_item with take-back, wear and throw, enchantment-free content, the in-hand gold push for all flails (items/melee.rs). ADDED: (1) item part moved to items/flail.rs, gated by items::allowed. (2) Turning the flail setting off ends a ball that is out. (3) A ball's hit on a player no longer sets off the main-hand weapon's push: it is the owner's player_attack, so living_damage_post took it for a melee hit (golden flail, or any weapon in the main hand with the flail in the off hand). HOOKS: use_item = click; entity tick = tether and leaving (other item, owner dead, logged out or in another dimension); hurt_enemy, living_damage_post, server_tick = gold push in hand; item_model_property = handle icon; submit_custom_geometry = chain. DECISIONS: either hand may hold the flail; creative throws cost no wear; a flail breaks by today's rule (hurt_and_break) only when its wear is already at the maximum, so max+1 throws attempted, as the original; the ball is not saved, so after a rejoin the flail shows whole. UNPROVEN until played: everything in this slice; fix 3 rests on the engine firing living_damage_post inside EntityRef::hurt, read from its code, and has no scenario. PLAY FIRST: 'iron flail swings out one ball a click', 'golden flail with its durability used up breaks on the throw', flails.json both scenarios, 'golden flail in the hand pushes what it hits by 0.2', flail.json 'the ball goes when its owner holds something else', 'no ball is left when its owner leaves and comes back', 'two players have a ball each'. make agent-gate not run, as told.

## Resolution

### 2026-12-30T09:04:37Z · @conductor

The flail item now lives in items/flail.rs. Click, take-back, wear, break, sound, chain, icon and pull-back already existed in entities/flail.rs; the item half was moved, and two faults fixed. Clippy,
