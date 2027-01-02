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

# openblocks: spec part gadgets

Part mode, part `gadgets`: the Java in target/fleet/parts/openblocks/gadgets.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:35:30Z · @spec-writer

[spec-writer] partial: Gadgets part spec, features and 39 tickets written; the tasty_clay/info_book id rename and the pedometer tracker split are not applied yet, and the ticket check still reports my pedometer size and base-content ordering.
Files: planning/mods/openblocks.parts/gadgets.md, planning/mods/openblocks.parts/gadgets.features.json, planning/mods/openblocks.tickets/gadgets.json, target/fleet/scratch/openblocks-spec-gadgets/gen.py
STATUS: partial. SPEC: planning/mods/openblocks.parts/gadgets.md. REGISTRY: 8 items, 0 blocks. TICKETS: 39 tickets, 2280k tokens; keys depended on in other parts: base-scaffold, base-content (not written yet). HOOKS: item, armor, sound, render, key, container hooks as in the spec; gaps listed as follow_ups. CORE: none needed. OPEN: lore, bricks, brick-key, info-book-join have no contract ticket. Left to do: rename tastyClay->tasty_clay and infoBook->info_book (outline ids) in gen.py, gadgets.md headings and gadgets.features.json; split gadgets-pedometer into gadgets-pedometer-tracker (6 members) and gadgets-pedometer (4 members, after the tracker); rerun gen.py and make fleet-tickets MOD=openblocks CHECK=1.

### 2026-12-29T22:42:41Z · @spec-writer

[spec-writer] done: gadgets part finished: tasty_clay and info_book ids, pedometer split into tracker and item, engine gaps named, one gap left; 40 tickets, 2370k; fleet-tickets check has no gadgets lines.
Files: planning/mods/openblocks.parts/gadgets.md, planning/mods/openblocks.parts/gadgets.features.json, planning/mods/openblocks.tickets/gadgets.json, target/fleet/scratch/openblocks-spec-gadgets/gen.py
REGISTRY: 8 items, 0 blocks. TICKETS: 40 tickets, 2370k tokens; keys depended on in other parts: base-scaffold, base-content (base part). HOOKS: item, armor, sound, render, key, container, item_container, player_open_mod_menu, item_entity_set_never_pickup, level_use_item_on_block, block_state_rotated, level_seed, head display. CORE: none needed. OPEN: 0 open questions in the outline; lore, brick_manager, brick_key, info_book_join and pedometer_tracker carry no contract ticket (no block or item). Feature ids aligned with the merged file: brick_manager and sound_events.

## Resolution

### 2026-12-29T22:42:42Z · @conductor

gadgets part finished: tasty_clay and info_book ids, pedometer split into tracker and item, engine gaps named, one gap left; 40 tickets, 2370k; fleet-tickets check has no gadgets lines.
