---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: obsidian-pressure-plates-6
labels:
- key:blocks-code
- mod:oxidized_pressure_plates
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@obsidian-pressure-plates-62', '@obsidian-pressure-plates-57', '@obsidian-pressure-plates-58', '@obsidian-pressure-plates-59', '@obsidian-pressure-plates-60']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: Plate behaviour: press, release, signal, click, support

Native behaviour of the 8 plates as block parts, in one table of 8 rows (kind, silent). First settle the block template (Q4), and set it in the 8 block files: a thin block without collision on which vanilla's own plate trigger, box and click do not run. This ticket may change only the template and what follows from it in those files. Then: entity_inside on an unpressed plate looks in the box (x and z 0.125 to 0.875, y 0 to 0.25) for a player (obsidian) or a mob (mossy), never one that ignores plates or a spectator, and presses at once; every 20 ticks a pressed plate looks again and stays or releases; a random tick looks again too. Signal weak 15 on every side and strong 15 into the block below; neighbours of the plate and of the block below updated on each change and on removal of a pressed plate. Click volume 0.3, pitch 0.6 on press and 0.5 on release, none on silent plates. can_survive: solid top or a fence below. Pistons break it. Every hook checks the oxidized_pressure_plates: namespace first. Keep the decisions (who counts, next state, signal per side, which click) as plain functions in plate.rs with unit tests there, among them that silent plates never click. Done: the unit tests pass, and the L2 and L4 scenarios of the 8 plates pass.

Size: ~160k tokens.
Covers: obsidian_pressure_plate, shrouded_obsidian_pressure_plate, silent_obsidian_pressure_plate, shrouded_silent_obsidian_pressure_plate, mossy_pressure_plate, shrouded_mossy_pressure_plate, silent_mossy_pressure_plate, shrouded_silent_mossy_pressure_plate, plate_detection, plate_signal
Read first: spec 2.1 Variants and metadata, 2.2 Who presses a plate, 2.3 Pressing, releasing, signal, 3.1 All plates, 9. Hooks needed
Java: BlockMultiPressurePlate#getPlateState, BlockMultiPressurePlate#setStateIfMobInteractsWithPlate, BlockMultiPressurePlate#func_149695_a
Files: mods/oxidized_pressure_plates/hooks/src/lib.rs, mods/oxidized_pressure_plates/hooks/src/plate.rs, mods/oxidized_pressure_plates/hooks/Cargo.toml, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/*.json

## Comments

### 2026-12-28T15:34:09Z · @conductor

Also in this ticket: the original puts the plates in vanilla's Redstone tab, and a creative_tab JSON can only make a new tab. Listen to edit_creative_mode_tab_contents for minecraft:redstone_blocks and append the 8 plates in the order of planning/mods/oxidized_pressure_plates.contract/creative_tab.json. The content uses template minecraft:stone_pressure_plate as a first, untested choice: it probably runs vanilla's own trigger, box and click; you decide and may edit the template line of the 8 block files. Test with make hooks-cargo MOD=oxidized_pressure_plates (cargo on hooks/ directly finds no horizon/ in a worktree; its build is warm).

### 2026-12-28T15:42:50Z · @hook-engineer

[hook-engineer] done: The 8 plates have their native behaviour in one block part, on a minecraft:moss_carpet template without collision. 6 unit tests, clippy, check-mods and agent-gate pass; the L2 and L4 scenarios have NOT been played yet (no game was built), so that part of the ticket's Done is for the conductor's live run.
Files: mods/oxidized_pressure_plates/hooks/src/lib.rs, mods/oxidized_pressure_plates/hooks/src/plate.rs, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/obsidian_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/shrouded_obsidian_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/silent_obsidian_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/shrouded_silent_obsidian_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/mossy_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/shrouded_mossy_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/silent_mossy_pressure_plate.json, mods/oxidized_pressure_plates/content/data/oxidized_pressure_plates/horizon/block/shrouded_silent_mossy_pressure_plate.json
STATUS: done (live scenarios not played)
HOOKS: entity_inside -> notes an unpressed plate, server only; tick_block, random_tick -> note the plate, skip the template's tick; server_tick (end phase) -> looks in the box, presses or releases, updates the neighbours of the plate and of the block below, clicks; on_place, tick_block -> schedule the next look 20 ticks later while pressed; is_signal_source, block_signal -> weak 15 on every side, strong 15 down; affect_neighbors_after_removal -> updates the plate's neighbours at once, those of the block below at the end of the same tick; can_survive -> rigid top or #minecraft:fences below; server_stopped -> clears the notes.
TEMPLATE (Q4): minecraft:moss_carpet with a boolean powered property, random_ticks, our own shapes (1 pixel, pressed half a pixel) and empty collision_shapes. It has no plate trigger or click.
CHECK IN THE LIVE RUN, assumed and not seen working: (1) on_place is heard when only powered changes (vanilla's onPlace is); if not, a plate is released only by a random tick. (2) Pistons break the plate through moss_carpet's own DESTROY reaction, which I took from vanilla; no piston_push_reaction hook was written. (3) moss_carpet drops the plate when can_survive says no.
The press lands at the end of the tick in which the entity moved in. Spectators are left out by entities_in itself, as its doc says. The bat is the only mob named as ignoring plates.
GAPS: see follow_ups.
CHECK: make check-mods MOD=oxidized_pressure_plates pass; make agent-gate pass; make hooks-cargo test (6) and clippy pass

## Resolution

### 2026-12-28T15:42:52Z · @conductor

The 8 plates have their native behaviour in one block part, on a minecraft:moss_carpet template without collision. 6 unit tests, clippy, check-mods and agent-gate pass; the L2 and L4 scenarios have NO
