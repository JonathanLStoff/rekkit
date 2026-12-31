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

# openblocks: spec part sleep

Part mode, part `sleep`: the Java in target/fleet/parts/openblocks/sleep.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:58:07Z · @spec-writer

[spec-writer] done: Part sleep written: one item (sleeping_bag), its asm patch, the engine gap for a bed-free sleep and the isInBed read; 5 tickets (2 contract, 1 content, 2 code rules/return, 1 render).
Files: planning/mods/openblocks.parts/sleep.md, planning/mods/openblocks.parts/sleep.features.json, planning/mods/openblocks.tickets/sleep.json
TICKETS: 5 tickets, about 420k tokens. Keys depended on in other parts: base-scaffold, base-content (content ticket). Id is sleeping_bag. Engine gaps: no host call sleeps a player at a bare position (all living_* sleep calls need a bed); no is-in-bed answer for a worn item (asm patch of EntityPlayer.isInBed). HOOKS: can_player_sleep, player_bed_leave, can_continue_sleeping, player_counts_for_sleep, sleepers_needed. CORE: none used. OPEN: 2 (gaps above) plus a stale duplicate. Duplicate: planning/mods/openblocks.features.json holds an item entry id sleepingbag (from my first merge, not mine to edit) next to the map entry sleeping_bag (name Sleeping Bag); the check reports 'no ticket covers item sleepingbag'. The conductor should remove the stale one. Display name not checked (lang file).

## Resolution

### 2026-12-29T22:58:07Z · @conductor

Part sleep written: one item (sleeping_bag), its asm patch, the engine gap for a bed-free sleep and the isInBed read; 5 tickets (2 contract, 1 content, 2 code rules/return, 1 render).
