---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: nether-ores
labels:
- step:1
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: spec parts A (blocks, items)

## Description

## Comments

### 2026-12-27T22:39:00Z · @spec-writer

[spec-writer] done: Blocks and items parts written: 33 blocks, 7 features, 18 tickets (4 build, 14 small contract tickets). The ticket check is clean for these parts; its 7 remaining problems are ids of the entities, ore gen and other parts.
Files: planning/mods/rusty_nether_ores.parts/blocks.md, planning/mods/rusty_nether_ores.parts/blocks.features.json, planning/mods/rusty_nether_ores.parts/blocks2.md, planning/mods/rusty_nether_ores.parts/blocks2.features.json, planning/mods/rusty_nether_ores.parts/items.md, planning/mods/rusty_nether_ores.parts/items.features.json, planning/mods/rusty_nether_ores.parts/items2.md, planning/mods/rusty_nether_ores.parts/items2.features.json, planning/mods/rusty_nether_ores.tickets/blocks.json, planning/mods/rusty_nether_ores.tickets/blocks2.json, planning/mods/rusty_nether_ores.tickets/items.json, planning/mods/rusty_nether_ores.tickets/items2.json, planning/mods/rusty_nether_ores.md, planning/mods/rusty_nether_ores.features.json
STATUS: done
SPEC: planning/mods/rusty_nether_ores.md (parts merged in by the check)
TICKETS: 18 tickets, 1220k tokens: blocks2-textures, blocks2-content, blocks2-drops, blocks2-hazards, and 7 pairs blocks2-tests-{a,b}-*. More than the 6 to 10 asked for: tracker.py wants each covered id's own contract file named in two test-smith tickets, and allows 6 files a ticket, so 40 ids need 7 pairs. Keys depended on in other parts: none known; blocks2-hazards needs the entities part's armed_ore and hellfish.
HOOKS: block_drops, exp_drop, on_destroyed_by_player, player_destroyed_block, on_block_exploded, block_changed, mob_set_target, level_spawn_entity, level_play_sound
CORE: none
OPEN: 1 (which item, if any, a nether iridium ore drops)

## Resolution

### 2026-12-27T22:39:02Z · @conductor

Blocks and items parts written: 33 blocks, 7 features, 18 tickets (4 build, 14 small contract tickets). The ticket check is clean for these parts; its 7 remaining problems are ids of the entities, ore
