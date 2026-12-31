---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-guns
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-guns', '@balkons-weaponmod-musket', '@balkons-weaponmod-contracts-19', '@balkons-weaponmod-contracts-20', '@balkons-weaponmod-contracts-21', '@balkons-weaponmod-contracts-22']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Reloading, musket, bayonet and blunderbuss

The shared reload on reload.rs of the domain crate: state on the stack (a custom data key), use_item, the use's length a step, release_using, ammunition from the inventory, raised as a block while reloading and as a bow while aiming; a table a gun kind that bows.rs fills for the crossbow and blowgun. Then the two muskets and the blunderbuss: shoot_bullet, shoot_pellets, wear, sounds, muzzle smoke, the push back and the view kick (server push by player_set_velocity, view by the client). The state changes on the stack must not restart the use or the hand's animation (should_cause_reequip_animation). Done: the scenarios of the covered ids pass.

Size: ~190k tokens.
Covers: reloading, musket, musket_bayonet, musket_round, musket_barrel, gun_stock, blunderbuss, blunderbuss_shot, blunderbuss_barrel
Read first: spec Reloading, Guns: musket, bayonet, blunderbuss, Entities on Horizon, Item sounds
Java: WM_ItemReloadable#a, WM_ItemReloadable#cycleReloadProgress
Files: mods/balkons_weaponmod/hooks/src/items/guns.rs

## Comments

### 2026-12-30T09:12:10Z · @hook-engineer

[hook-engineer] done: Wired reload, aim, fire, recoil and raised-gun blocking for the musket, musket with bayonet and blunderbuss in items/guns.rs. Clippy, contract-check and check-mods are clean. Nothing was played: no scenario has run in the game yet.
Files: mods/balkons_weaponmod/hooks/src/items/guns.rs, mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/hooks/src/entities/projectile.rs
Already there: the domain rules (reload.rs: Gun, Reload, Press, kick, wear, sounds; weapons::ahead for the muzzle), the shots (entities/shots.rs fire_bullet and fire_pellets), the bayonet's stab (melee.rs and its item JSON). No item half existed. Added: items/guns.rs, three forwards and two calls in lib.rs, and Puff::Flame in projectile.rs. No item JSON or planning file changed.
Hooks: use_item (press: empty click, step, loaded with swing, aim; the client only refuses an empty gun); use_duration (20 ticks a step, else held); use_animation_v2 (block while reloading or just loaded, bow while aiming); living_entity_use_item_finish (step done, written on the stack); living_entity_use_item_stop (let go: reset, ready or fire; used instead of release_using because it names the hand); living_shield_block (half a blow); should_cause_reequip_animation (no dip on a state change); server_tick (drops raised entries whose use ended); server_stopped.
Loaded state: only on the stack, minecraft:custom_data key "reload" (Reload::code), removed when unloaded. A static list RAISED holds who has a gun raised to reload, for the blow halving only; it never decides the load.
Decisions: no blocks_attacks component on guns, because the engine does not count down the use of an item that has it and a reload step would never end; the blow is halved by living_shield_block instead, except for damage in minecraft:bypasses_shield. Shots leave first, then one round is taken (other hand, then first inventory slot); if no projectile spawns the gun stays loaded and nothing is taken. Creative takes no round and no wear. Ammunition in the off hand counts. No underwater rule: the spec has none. The view kick is set on the server (moves the host's own view) and also on a server's client by set_local_rotation. The kick back is horizontal, along the view including its pitch.
Unproven until played, play first: "a musket fires only after both reload steps"; "a musket let go in the middle of a reload starts it over"; "a musket shot kicks the player back and the view up"; "the shot that breaks a musket still flies, without a kick"; "a gun halves a blow while it is held to reload, not while it aims"; "a musket loaded and put away before the button is let go stays loaded"; "a loaded musket is still loaded after a relog"; "two muskets keep their own load"; "a blunderbuss shot costs 4 durability and 1 blunderbuss shot"; "a musket with bayonet stabs for 7 and wears 1". The view kick for a guest on a server has no scenario.
For the bows bead: crossbow and blowgun can use Reloadable in guns.rs: add their names to GUNS and their kinds to shoot() (fire_bolt, fire_dart exist). recoil() always puffs muzzle smoke and lifts the view, so make the smoke depend on the gun.
No new domain rule and no rekkit_hooks helper is needed.

## Resolution

### 2026-12-30T09:12:10Z · @conductor

Wired reload, aim, fire, recoil and raised-gun blocking for the musket, musket with bayonet and blunderbuss in items/guns.rs. Clippy, contract-check and check-mods are clean. Nothing was played: no sc
