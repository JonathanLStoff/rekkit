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

# openblocks: spec part imaginary

Part mode, part `imaginary`: the Java in target/fleet/parts/openblocks/imaginary.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:59:42Z · @spec-writer

[spec-writer] partial: Imaginary group Java read and checked; outline and features file NOT written (token budget reached). Facts in target/fleet/progress/openblocks-spec-imaginary.md.
Files: target/fleet/progress/openblocks-spec-imaginary.md
REGISTRY: 1 block (imaginary), 6 items (imaginary, pencil_glasses, crayon_glasses, technicolor_glasses, serious_glasses, epic_eraser), 8 recipes (pencil, 16 crayon, crayon mixing, pencil glasses, crayon glasses, epic eraser, epic eraser recipe), 0 GUIs. TICKETS: not written. HOOKS: block_entity_submit, living_equipment, local_equipment, crafting_remainder, client_pick, player_pick_item, render_worn_equipment (not read in full). CORE: none needed. OPEN: 6 (see follow_ups and the progress file). Left to do: write planning/mods/openblocks.parts/imaginary.md (with ## For base) and imaginary.features.json from the progress file; the one open hook check is render_worn_equipment (armour texture support) and whether a mod block can keep client fade state.

### 2026-12-29T23:11:59Z · @spec-writer

[spec-writer] done: imaginary part written: outline (imaginary.md with ## For base and hooks table), features (1 block, 6 items, 15 features), 22 tickets (6 contract, 5 data, 11 code, 1320k); fleet-tickets CHECK=1 clean for every imaginary line.
Files: planning/mods/openblocks.parts/imaginary.md, planning/mods/openblocks.parts/imaginary.features.json, planning/mods/openblocks.tickets/imaginary.json
TICKETS: 22 tickets, 1320k tokens, keys depended on in other parts: none; they depend on base-scaffold, base-content and base-config (loot setting). REGISTRY: 1 block (imaginary), 6 items, 8 recipe entries (pencil, 16 crayons, crayon mixing, pencil glasses, crayon glasses, epic eraser, epic eraser shapeless), 0 GUIs. HOOKS: use_item_on_block, block_entity_submit, block_entity_update_tag, block_entity_sync, block_entity_data_received, block_entity_on_load, clone_item_stack, client_pick, living_equipment_change, local_equipment, render_worn_equipment, crafting_remainder, entity_set_collision_exclusions, set_collision_exclusions, client_set_block, client_reset_block, client_block_changed, chunk_sent, player_show_block (fallback), loot_table_load; API levels: none beyond these. CORE: none needed. OPEN: 2 (half panel outline; whether client_set_block changes targeting: the targeting ticket tests it first). Also one decision open: the pick stack's mode (see imaginary.md Open questions), 3 open in total. fleet-tickets MOD=openblocks CHECK=1 merged the part outlines into planning/mods/openblocks.md and openblocks.features.json (the tool's own step, not my files). The collision/outline gap from the earlier notes is NOT reported: the conductor's answer (content JSON context shapes, entity_set_collision_exclusions, client_set_block) covers it.

## Resolution

### 2026-12-29T23:11:59Z · @conductor

imaginary part written: outline (imaginary.md with ## For base and hooks table), features (1 block, 6 items, 15 features), 22 tickets (6 contract, 5 data, 11 code, 1320k); fleet-tickets CHECK=1 clean
