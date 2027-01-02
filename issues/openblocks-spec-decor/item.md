---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: open-blocks
labels:
- mod
- mod:openblocks
- path:planning/mods/openblocks
- step:1
- role:spec-writer
closed: 2026-12-29
closed_by: conductor
---

# openblocks: spec part decor

Part mode, part `decor`: the Java in target/fleet/parts/openblocks/decor.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:45:27Z · @spec-writer

[spec-writer] partial: decor outline and features written for flag, sky, trophy (25 kinds) and donation_station; tickets file not written; fleet-tickets check not run. Token budget reached.
Files: planning/mods/openblocks.parts/decor.md, planning/mods/openblocks.parts/decor.features.json, target/fleet/progress/openblocks-spec-decor.md
TICKETS: 0 written (planned 22: contract a/b for [flag, donation_station], [sky], [trophy]; content for flag, sky, trophy, donation_station; code for flag, sky, trophy-kinds, trophy, trophy-drop-rule, five trophy behaviour groups (drop, creeper-skeleton, fire-potions, world-placement, enderman), donation_station, donation_station-screen). Left to do: write planning/mods/openblocks.tickets/decor.json; run make fleet-tickets MOD=openblocks CHECK=1; in decor.features.json remove nothing further (the sky 'not a redstone conductor' phrase was already dropped in the outline and features edit was blocked, so check that line reads 'L3: material iron; inverted items show the tooltip for inverted'). RESULT FIELDS: STATUS partial; REGISTRY: 4 blocks (flag, sky, trophy, donation_station), 0 own items, 0 recipes counted here besides the 5 recipe rows in decor.md (flag 1, sky 2 plus normal, donation 1); GUIs: 1 (donation station). TICKETS: 0 of planned 22; keys depended on in other parts: base-scaffold, base-content (data tickets). HOOKS: block_entity_submit, block_entity_view_distance, model_part, default_block_use, set_placed_by, on_block_placed_by, use_item, use_on, neighbor_changed, level_has_neighbor_signal, tick_block, block_entity_tick, living_drops, level_explode, entity_set_remaining_fire_ticks, level_spawn_item, mob_effect_added. CORE: none needed beyond base (c:glass/colorless, c:chests/wooden, c:rods/wooden, carpet, porkchop tags). OPEN: 7 (see decor.md Open questions).

### 2026-12-29T22:52:17Z · @spec-writer

[spec-writer] done: decor part: outline open questions answered, features corrected, tickets written (29 tickets, 2200k); fleet-tickets check has no decor problem
Files: planning/mods/openblocks.parts/decor.md, planning/mods/openblocks.parts/decor.features.json, planning/mods/openblocks.tickets/decor.json
REGISTRY: 4 blocks (flag, sky, trophy, donation_station), 0 own items, 0 recipe rows beyond flag 1, sky 2, donation 1 (trophy none), 1 GUI (donation station). TICKETS: 33 tickets; keys depended on in other parts: base-scaffold (module files), base-content (en_us, creative tab, tags); base must add trophy to the registration order (base.md around line 226 lists flag, sky, donation_station only). HOOKS: block_entity_submit, model, block_entity_view_distance, default_block_use, set_placed_by, on_block_placed_by, use_item, use_on, neighbor_changed, level_has_neighbor_signal, tick_block, block_entity_tick, living_drops, level_explode, entity_set_remaining_fire_ticks, level_spawn_item, summon, loot_table_load, screen_draw, player_open_mod_menu, RenderLevelStage::AfterSky pipeline (sky). CORE: none beyond base (c:glass/colorless, c:chests/wooden, c:rods/wooden, minecraft:carpets, minecraft:porkchop, minecraft:redstone_torch, minecraft:ender_eye, minecraft:end_stone). OPEN: 1 (decor.md open question 3: donation station authors line, conductor to accept).

## Resolution

### 2026-12-29T22:52:18Z · @conductor

decor part: outline open questions answered, features corrected, tickets written (29 tickets, 2200k); fleet-tickets check has no decor problem
