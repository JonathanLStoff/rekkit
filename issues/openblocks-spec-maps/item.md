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

# openblocks: spec part maps

Part mode, part `maps`: the Java in target/fleet/parts/openblocks/maps.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:50:17Z · @spec-writer

[spec-writer] partial: maps outline written (projector, empty map, height map, cartographer, map data, recipes, hazards, hooks, For base); features.json not written and one UV line to correct; context budget reached.
Files: planning/mods/openblocks.parts/maps.md
REGISTRY: 4 blocks/items/entities groups: 1 block (projector), 2 items (empty_map, height_map), 1 item+entity (cartographer), 0 GUIs counted separately (projector screen is 1). RECIPES: 5 (projector x2 shaped, empty map shaped, map clone, map resize; cartographer shapeless = 6 total entries). HOOKS: block_state_light_emission, level_block_state, level_fluid_state, map_color, level_new_map, level_set_map_custom_data, level_map_custom_data, level_spawn_entity, entity_move_self, entity_teleport_to, entity_hurt, entity_spawn_at_location, player_by_name, use_item, use_without_item, block_entity_submit, render_level_stage, tooltip, server_tick. CORE: none (maps uses no rekkit_core concept checked). OPEN: 4 (mapping order units; litWhenDisplayingMap unused; projector rotation save; atlas capacity). Map custom data size not checked.

### 2026-12-29T22:56:00Z · @spec-writer

[spec-writer] done: maps part: cone UV corrected in maps.md; maps.features.json written (1 block, 3 items, 1 entity, 12 features); maps.json with 20 tickets (about 1925k tokens); make fleet-tickets CHECK=1 clean for every maps line.
Files: planning/mods/openblocks.parts/maps.md, planning/mods/openblocks.parts/maps.features.json, planning/mods/openblocks.tickets/maps.json
REGISTRY: 1 block (projector), 3 items (empty_map, height_map, cartographer), 1 entity (cartographer, id 705), 2 custom recipes (map_clone, map_resize), 1 screen (projector). TICKETS: 20 tickets, 1925k tokens. Keys depended on in other parts: base-scaffold, base-content, base-textures. HOOKS: block_state_light_emission, level_block_state, level_fluid_state, map_color, block_state_is_air, level_new_map, level_set_map_custom_data, level_map_custom_data, level_spawn_entity, entity_move_self, entity_teleport_to, entity_hurt, entity_spawn_at_location, player_by_name, use_item, use_without_item, use_item_on_block, block_entity_submit, render_level_stage, tooltip, server_tick, player_open_mod_menu, player_back_mod_menu_slots. CORE: none. OPEN: 4 from the outline (mapping order units, litWhenDisplayingMap, projector rotation save, atlas capacity), all answered by the conductor. Map custom data size not checked. Projector screen ticket uses a Page over the GUI texture. Java member names in tickets come from the outline and were not re-verified against the Java.

## Resolution

### 2026-12-29T22:56:01Z · @conductor

maps part: cone UV corrected in maps.md; maps.features.json written (1 block, 3 items, 1 entity, 12 features); maps.json with 20 tickets (about 1925k tokens); make fleet-tickets CHECK=1 clean for ever
