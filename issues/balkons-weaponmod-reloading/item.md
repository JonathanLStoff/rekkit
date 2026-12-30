---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-guns
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-melee-2', '@balkons-weaponmod-guns', '@balkons-weaponmod-musket', '@balkons-weaponmod-contracts-19', '@balkons-weaponmod-contracts-20', '@balkons-weaponmod-contracts-21', '@balkons-weaponmod-contracts-22']
---

# balkons_weaponmod: Reloading, musket, bayonet and blunderbuss

The shared reload on reload.rs of the domain crate: state on the stack (a custom data key), use_item, the use's length a step, release_using, ammunition from the inventory, raised as a block while reloading and as a bow while aiming; a table a gun kind that bows.rs fills for the crossbow and blowgun. Then the two muskets and the blunderbuss: shoot_bullet, shoot_pellets, wear, sounds, muzzle smoke, the push back and the view kick (server push by player_set_velocity, view by the client). The state changes on the stack must not restart the use or the hand's animation (should_cause_reequip_animation). Done: the scenarios of the covered ids pass.

Size: ~190k tokens.
Covers: reloading, musket, musket_bayonet, musket_round, musket_barrel, gun_stock, blunderbuss, blunderbuss_shot, blunderbuss_barrel
Read first: spec Reloading, Guns: musket, bayonet, blunderbuss, Entities on Horizon, Item sounds
Java: WM_ItemReloadable#a, WM_ItemReloadable#cycleReloadProgress
Files: mods/balkons_weaponmod/hooks/src/items/guns.rs
