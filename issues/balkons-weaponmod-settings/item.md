---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:other-settings
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-scaffold', '@balkons-weaponmod-item-49', '@balkons-weaponmod-48', '@balkons-weaponmod-entity-2', '@balkons-weaponmod-dynamite', '@balkons-weaponmod-contracts-25', '@balkons-weaponmod-contracts-26']
closed: 2026-12-30
closed_by: conductor
---

# ferris_weaponry: Settings file, and the frame of the item hooks

settings.rs: the TOML file by register_configs, read again when it changes, on the domain crate's settings.rs. A family that is off: its recipes gone (recipe_sources), out of the creative tab (edit_creative_mode_tab_contents), its use refused; the items stay registered. Point the function entities-dynamite left in blast.rs for the block damage switches at it. mod.rs: `allowed(item)` for the other item tickets, and one register call each into melee.rs, warhammer.rs, thrown.rs, flail.rs, guns.rs, bows.rs, dynamite.rs, fire_rod.rs, place.rs and dispenser.rs, made here empty (their tickets fill them); lib.rs only calls items::register. Done: the hooks crate builds and the file is written with every key on.

Size: ~130k tokens.
Covers: settings
Read first: spec Settings in the port, 8. Hazards, 9. Hooks needed
Files: mods/balkons_weaponmod/hooks/src/items/mod.rs, mods/balkons_weaponmod/hooks/src/items/settings.rs, mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/hooks/src/entities/blast.rs

## Comments

### 2026-12-30T08:14:27Z · @hook-engineer

[hook-engineer] done: The settings file is written, read and re-read; off families lose recipes and, from the next world opened, their creative tab entries. The item hook frame is in place. Not played.
Files: mods/balkons_weaponmod/hooks/src/lib.rs, mods/balkons_weaponmod/hooks/src/entities/blast.rs, mods/balkons_weaponmod/hooks/src/items/mod.rs, mods/balkons_weaponmod/hooks/src/items/settings.rs, mods/balkons_weaponmod/hooks/src/items/melee.rs, mods/balkons_weaponmod/hooks/src/items/warhammer.rs, mods/balkons_weaponmod/hooks/src/items/guns.rs, mods/balkons_weaponmod/hooks/src/items/bows.rs, mods/balkons_weaponmod/hooks/src/items/dynamite.rs, mods/balkons_weaponmod/hooks/src/items/fire_rod.rs, mods/balkons_weaponmod/hooks/src/items/place.rs, mods/balkons_weaponmod/hooks/src/items/dispenser.rs, planning/horizon-gaps.md
STATUS: done, UNTESTED in the game (no native build, no harness, agent-gate not run, as ordered).
HOOKS: register_configs -> config/balkons_weaponmod-common.toml with the domain TEXT (every key true). config_loading, config_reloading -> items::settings::read; missing or bad values are true, each problem is logged. edit_creative_mode_tab_contents -> removes the items of off families from every tab. crafting_recipe_choice -> skips an off family's recipe when another recipe matches, so vanilla's spears can be made with spears off. prepare_item_craft_result, prepare_block_craft -> no result for an off item, in grids and crafters.
FOR ITEM TICKETS: items::allowed(full_item_id) -> bool; items::settings::settings() -> Settings (Copy; give it to Dispense::of). Each items/<module>::register is empty and already called. blast::setting(name) now answers the real value.
BRIEF: recipe_sources, named by the ticket, only lends ingredient containers and cannot remove a recipe, so the result hooks are used. items/flail.rs and items/thrown.rs were not made: those item parts already live in entities/flail.rs and entities/thrown.rs, with their settings checks.
CANNON-2 STATE: the crate compiled at the start, nothing was repaired. No cannon-2 edits, progress file or scratch folder found. cannon.rs, seat.rs and cannon_ball.rs all date from 12-29 23:23, before cannon-2 stopped. seat.rs is three stubs (rider None, sit false, throw_off nothing); cannon_ball.rs only attaches the Plain projectile, with no blast, no use of CANNON_BREAKS_BLOCKS and no renderer. Missing: all of seat, aiming, firing and ball. cannon.rs already calls seat::rider, sit and throw_off.
DECISIONS: Common config, as other mods here, so it is not synced: a client with other settings than its server may mispredict a use, the server decides. Hiding a recipe is by result; it stays loaded, so a recipe viewer or an already known recipe book entry may still show it. A grid open while the file is saved keeps its shown result until the grid changes. Listening to crafting_recipe_choice makes the engine try every recipe for each grid.
READY TO PLAY: settings: every family has its recipe; every family off gives nothing; a family off takes its parts along; items of an off family stay. flails: flail setting off. javelin: javelin setting off, not thrown. spears and knives: can-throw-spear and can-throw-knife off, not thrown.
NOT READY: settings, creative tab (engine gap: tab follows only from the next world opened); right-click of an off family waits for halberd, battleaxe and fire rod uses; a dispenser with families off waits for dispenser.rs; block damage switches wait for dynamite's throw and the cannon ball; the other setting-off scenarios pass only vacuously until their item tickets are done.
CHECK: hooks clippy clean, contract-check OK, check-mods OK.

## Resolution

### 2026-12-30T08:14:27Z · @conductor

The settings file is written, read and re-read; off families lose recipes and, from the next world opened, their creative tab entries. The item hook frame is in place. Not played.
