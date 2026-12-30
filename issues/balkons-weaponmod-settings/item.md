---
created: 2026-12-29
updated: 2026-12-29
type: task
status: open
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-settings
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-item-49', '@balkons-weaponmod-48', '@balkons-weaponmod-entity-2', '@balkons-weaponmod-dynamite', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26']
---

# balkons_weaponmod: Settings file, and the frame of the item hooks

settings.rs: the TOML file by register_configs, read again when it changes, on the domain crate's settings.rs. A family that is off: its recipes gone (recipe_sources), out of the creative tab (edit_creative_mode_tab_contents), its use refused; the items stay registered. Point the function entities-dynamite left in blast.rs for the block damage switches at it. mod.rs: `allowed(item)` for the other item tickets, and one register call each into melee.rs, warhammer.rs, thrown.rs, flail.rs, guns.rs, bows.rs, dynamite.rs, fire_rod.rs, place.rs and dispenser.rs, made here empty (their tickets fill them); lib.rs only calls items::register. Done: the hooks crate builds and the file is written with every key on.

Size: ~130k tokens.
Covers: settings
Read first: spec Settings in the port, 8. Hazards, 9. Hooks needed
Files: mods/balkons_weaponmod/hooks/src/items/mod.rs, mods/balkons_weaponmod/hooks/src/items/settings.rs, mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/hooks/src/entities/blast.rs
