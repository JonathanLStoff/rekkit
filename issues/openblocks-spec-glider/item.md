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

# openblocks: spec part glider

Part mode, part `glider`: the Java in target/fleet/parts/openblocks/glider.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:48:42Z · @spec-writer

[spec-writer] done: Glider part written: hangglider item and hang_glider entity outline with every flight, thermal, variometer, key, pose and draw number and its side; 10 tickets (1040k) that pass fleet-tickets CHECK for the glider lines.
Files: planning/mods/openblocks.parts/glider.md, planning/mods/openblocks.parts/glider.features.json, planning/mods/openblocks.tickets/glider.json
TICKETS: 10 tickets, 1040k tokens (contract a and b for hangglider and hang_glider; flight, thermal, vario (pure Rust); hangglider content; hang_glider entity; hangglider item; vario keys and audio hooks; render, pose and hand). Keys depended on in other parts: base-scaffold, base-content, base-config, base-materials-content-1 (gliderwing), base-textures. HOOKS: declare_general_entity, level_spawn_entity, entity_teleport_to, set_local_player_velocity, player_set_velocity, entity_set_velocity, entity_reset_fall_distance, reset_local_fall_distance, use_without_item, register_key_mapping, open_audio_stream, set_player_pose, register_entity_renderers, render_hand, level_day_time, level_is_raining, level_precipitation_at, level_seed, entity_is_shift_key_down. CORE: none used; the two-octave perlin for the thermal is kept in the group (not in rekkit_core). Decisions: the flight runs on both sides (owner client predicted, server mirrors); the per-player glider record is cleared at once when a glider ends (the Java's weak maps leave a stale entry until GC: a fix); the Java's variometer quirks (five-tick window divided by 4.0, starting beeper volume 2560, watchdog of 11 missed 50 ms wakes) are kept. Not checked (never guessed): the vanilla 1.7.10 perlin algorithm and seed element get(6), the biome rainfall int, about 20 player field codes not in names.md, the entity's default hitbox, the item's max stack size, the lang names, the perlin output range (so whether the strong case occurs). fleet-tickets CHECK: no problem in the glider lines (the remaining messages are other parts' missing coverage).

## Resolution

### 2026-12-29T22:48:42Z · @conductor

Glider part written: hangglider item and hang_glider entity outline with every flight, thermal, variometer, key, pose and draw number and its side; 10 tickets (1040k) that pass fleet-tickets CHECK for
