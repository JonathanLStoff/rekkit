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

# openblocks: spec part redstone

Part mode, part `redstone`: the Java in target/fleet/parts/openblocks/redstone.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:35:33Z · @spec-writer

[spec-writer] partial: Redstone part outlined (4 blocks, 1 GUI, 4 features) and 18 tickets written; make fleet-tickets CHECK=1 not yet run because the token budget ran out.
Files: planning/mods/openblocks.parts/redstone.md, planning/mods/openblocks.parts/redstone.features.json, planning/mods/openblocks.tickets/redstone.json, target/fleet/progress/openblocks-spec-redstone.md
REGISTRY: 4 blocks, 0 items, 0 recipes listed as separate entries (recipes are in each block's outline), 1 GUI. TICKETS: 18 tickets, about 1,400k tokens estimated (contracts 8 x 40k, content 4 x 60-70k, code 4 x 120-150k, screen 90k, draw 110k). Keys depended on in other parts: base-scaffold and base-content (assumed names; the base part must use them). HOOKS: block_signal, analog_output, entity_inside, use_without_item, block_entity_tick, block_entity_sync, level_play_sound, fake_player, level_entities_in, level_ray_trace_entities, model_part, menu_slot_changed, screen_slot, player_open_mod_menu, level_is_village, block_entity_view_distance, block_entity_render_bounding_box, entity_move_by, entity_move_self, entity_set_velocity, entity_position. CORE: none used. OPEN: 6 (village records, absolute entity move, line primitive, bear trap save, comparator field name, the test levels assumption). Left to do: run make fleet-tickets MOD=openblocks CHECK=1 and fix what it reports; confirm the spec headings 'bigbutton', 'bigbutton screen', 'target', 'beartrap', 'village_highlighter', 'For base' exist once the merge runs; confirm base-scaffold and base-content keys.

### 2026-12-29T22:42:48Z · @spec-writer

[spec-writer] done: redstone part finished: bear_trap id, pinning with entity_teleport_to and entity_set_velocity, village highlighter marks chunk sections with level_is_village (the port's one difference), the three gaps removed; 18 tickets, 1310k; fleet-tickets check has no redstone lines.
Files: planning/mods/openblocks.parts/redstone.md, planning/mods/openblocks.parts/redstone.features.json, planning/mods/openblocks.tickets/redstone.json
REGISTRY: 4 blocks, 1 screen (bigbutton), 0 items. TICKETS: 18 tickets, 1310k tokens; keys depended on in other parts: base-scaffold, base-content (base part). HOOKS: block_signal, analog_output, use_without_item, block_entity_tick, block_entity_sync, entity_inside, entity_teleport_to, entity_set_velocity, level_is_village, block_entity_submit, model_part, kept_model, fake_player, level_item_entities, menu hooks, player_open_mod_menu. CORE: none needed. OPEN: 3 open questions (the comparator's creature attribute field, the bear trap's save of synced fields, the level test levels). Bigbutton holds at least 1 tick; target keeps its last hit per block position.

## Resolution

### 2026-12-29T22:42:49Z · @conductor

redstone part finished: bear_trap id, pinning with entity_teleport_to and entity_set_velocity, village highlighter marks chunk sections with level_is_village (the port's one difference), the three gap
