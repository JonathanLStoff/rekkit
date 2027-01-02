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

# openblocks: spec part crane

Part mode, part `crane`: the Java in target/fleet/parts/openblocks/crane.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T23:03:54Z · @spec-writer

[spec-writer] partial: Crane part outline and features written (backpack, control, magnet, carried block, whitelists, drawing, sync and save, ends table). Only the tickets are left: not written.
Files: planning/mods/openblocks.parts/crane.md, planning/mods/openblocks.parts/crane.features.json
STATUS: partial (tickets not written)
SPEC: planning/mods/openblocks.parts/crane.md (with ## For base)
REGISTRY: map mode not run (part mode)
TICKETS: 0 tickets written (the tickets agent writes them); keys other parts expect: crane-carried-block (egg-goldenegg-lift is after it)
HOOKS: player_tick_post, on_entity_swing, on_left_click_entity, living_start_using_item, living_release_using_item, entity_start_riding, entity_mount, entity_passengers, entity_dismount_location, level_entities_in, level_set_block, block_entity_data, block_entity_merge_data, block_state_destroy_speed, block_state_solid_render, render_non_living_pre, render_player_pre, render_first_person_body, render_level_stage, render_worn_equipment, local_chest_armor, player_logged_out, entity_leave_level, add_payload (mod packet for the carried block's id and meta); gap: a mod entity's own synced value (same as glider, not re-filed)
CORE: rekkit_core inventory (stored contents drop), side (server-only tick and placement); no new core items needed
OPEN: 5 (lifting other players; owner dimension change release; vehicle link across chunk save; render type 0 list and glass; lift count)
NOT WRITTEN HERE: MetaPointer.java (belongs to base's pointer item); MetaMiracleMagnet.java (left out with turtles); magnet 703 (turtle base class, left out)
CHECK: make fleet-tickets MOD=openblocks CHECK=1 reports only coverage problems for crane items and entities (no crane tickets yet) and egg's dependency on crane-carried-block.

### 2026-12-29T23:08:08Z · @spec-writer

[spec-writer] done: Crane part: outline brought in line with the conductor's answers, features rewritten, 15 tickets written in planning/mods/openblocks.tickets/crane.json; make fleet-tickets CHECK shows no crane problem (other parts still report theirs).
Files: planning/mods/openblocks.parts/crane.md, planning/mods/openblocks.parts/crane.features.json, planning/mods/openblocks.tickets/crane.json
TICKETS: 15 tickets, about 1470k tokens (4 contract tickets for items and 4 for entities are test-smith, 1 content, 10 code). Keys other parts depend on: crane-carried-block (egg-goldenegg-lift), crane-smooth-move (eye, EntitySmoothMove), crane-whitelists (egg). Also the crane depends on base-content, base-materials-content-1 and base-materials-content-2 (crane_engine, beam, crane_magnet, line). HOOKS: player_tick_post, on_entity_swing, on_left_click_entity, living_start_using_item, living_release_using_item, entity_start_riding, entity_mount, entity_passengers, entity_dismount_location, level_entities_in, level_set_block, block_entity_data, block_entity_merge_data, block_state_destroy_speed, block_state_solid_render, level_update_from_neighbour_shapes, render_non_living_pre, render_player_pre, render_first_person_body, render_level_stage, render_worn_equipment, local_chest_armor, player_logged_out, entity_leave_level, add_payload. CORE: rekkit_core inventory and side; no new core items. OPEN: 3 (see follow_ups). Entity contracts were added (player_magnet, mounted_block) because every entity gets two test-smith tickets; the brief named only the items. Collision-shape test for render type 0 was not checked against the hook list (make hook-find TEXT=collision not run).

## Resolution

### 2026-12-29T23:08:08Z · @conductor

Crane part: outline brought in line with the conductor's answers, features rewritten, 15 tickets written in planning/mods/openblocks.tickets/crane.json; make fleet-tickets CHECK shows no crane problem
