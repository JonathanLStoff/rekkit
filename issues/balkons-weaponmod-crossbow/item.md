---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-bows
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-reloading', '@balkons-weaponmod-contracts-21', '@balkons-weaponmod-contracts-22', '@balkons-weaponmod-contracts-23', '@balkons-weaponmod-contracts-24', '@balkons-weaponmod-contracts', '@balkons-weaponmod-contracts-2']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Crossbow and blowgun

Two more kinds of guns.rs: shoot_bolt with the aimed spread, shoot_dart with the drawn speed, their sounds, puff and view kick; creative shots cannot be picked up; a blowgun tap keeps the dart. The property ferris_weaponry:loaded from the stack. Touch neither minecraft:crossbow nor its hooks. Done: the scenarios of the covered ids pass.

Size: ~110k tokens.
Covers: crossbow, crossbow_bolt, blowgun, poisonous_dart
Read first: spec Crossbow and blowgun, Reloading, Guns: musket, bayonet, blunderbuss, Item sounds
Java: WM_ItemBlowgun#fire
Files: mods/balkons_weaponmod/hooks/src/items/bows.rs

## Comments

### 2026-12-30T09:22:19Z · @hook-engineer

[hook-engineer] done: The crossbow and blowgun reload, aim and shoot by the same Reloadable part as the guns; the crossbow's loaded sprite is read from its stack. Code written, compiled and file-checked; nothing played.
Files: mods/balkons_weaponmod/hooks/src/items/bows.rs, mods/balkons_weaponmod/hooks/src/items/guns.rs, mods/balkons_weaponmod/hooks/src/lib.rs
ALREADY THERE: reload rules, sounds, kick, ammunition (src/reload.rs); bolt and dart entities, renderers, fire_bolt, fire_dart, pick-up rule, poison and slowness for 160 ticks at level 1 (entities/shots.rs, projectile.rs); item JSON, models, crossbow.json's condition on ferris_weaponry:loaded. No content file changed.
ADDED: bows.rs attaches guns::Reloadable to crossbow and blowgun and answers the loaded property. guns.rs: Kind::Bolt and Kind::Dart shots, no wear call for a gun without wear, no velocity or rotation write when the kick is 0, puffs per gun (crossbow none, blowgun one poof at the muzzle), and the client view kick no longer needs a max damage, which these two items do not have. lib.rs forwards item_model_property to bows beside flail and melee.
HOOKS: use_item = press (reload step, loaded, aim breath, empty sound); use_duration = 20/10 tick step or hold; use_animation_v2 = block while reloading, bow while aiming; living_entity_use_item_finish = step done; living_entity_use_item_stop = shot on the server, view kick on the client; living_shield_block = half damage while reloading; item_model_property = loaded sprite.
STATE: only on the stack, key reload in minecraft:custom_data.
DECISIONS: the shot spawns first, then one round is taken; a blowgun tap under 3 ticks changes nothing (dart and load kept); the blowgun keeps one look, as in the original.
A Java read by a leaf agrees with the domain's sounds, pitches, kick, spread and puff position.
UNPROVEN UNTIL PLAYED, in this order: one reload step loads a crossbow; a crossbow shot costs 1 bolt and no durability; a crossbow shows its loaded sprite only while this one is loaded; a crossbow shot lifts the view and does not push; aiming a crossbow for 20 ticks narrows its spread; a tapped blowgun neither shoots nor uses its dart; aiming a blowgun for 20 ticks shoots faster; a blowgun shot moves neither the player nor the view; a loaded crossbow is still loaded after a relog. guns.rs is shared, so replay a musket and a blunderbuss shot too.
NOT DONE HERE: the dispenser scenarios of bolts and darts belong to the dispenser bead (items/dispenser.rs is empty). make agent-gate not run, as told.

## Resolution

### 2026-12-30T09:22:19Z · @conductor

The crossbow and blowgun reload, aim and shoot by the same Reloadable part as the guns; the crossbow's loaded sprite is read from its stack. Code written, compiled and file-checked; nothing played.
