---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-rules
- mod:balkons_weaponmod
- role:domain-builder
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-entity', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26', '@balkons-weaponmod-contracts-19', '@balkons-weaponmod-contracts-20']
---

# balkons_weaponmod: Item rules in the domain crate

Pure Rust, no engine types, random numbers from rekkit_core's XorShift64. weapons.rs: rows and materials to damage, durability, knockback, wear, mining speed, stab values, smash power and rest. reload.rs: the state machine (unloaded, step n, loaded, held since loading) with its inputs press, step over, release, and what each gives (sound, use length, shot). draw.rs: the three draw curves, spread, javelin critical, dynamite's fuse in the hand. settings.rs: the switches, defaults, which item each family takes along, parsing. dispense.rs: the table and the ball and powder pair. lib.rs only gets the mod lines. Done: the crate builds and the numbers match the spec.

Size: ~150k tokens.
Covers: weapon_stats, reloading, settings
Read first: spec 2.1 Weapon stats and melee hits, Reloading, Guns: musket, bayonet, blunderbuss, Halberd stab mode, Warhammer smash, Settings in the port, 2.20 Dispensers fire ammunition, Dynamite in the hand
Files: mods/balkons_weaponmod/src/weapons.rs, mods/balkons_weaponmod/src/reload.rs, mods/balkons_weaponmod/src/draw.rs, mods/balkons_weaponmod/src/settings.rs, mods/balkons_weaponmod/src/dispense.rs, mods/balkons_weaponmod/src/lib.rs
