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

# rusty_nether_ores: spec parts B (entities, ore gen)

## Description

## Comments

### 2026-12-27T22:44:03Z · @spec-writer

[spec-writer] done: Entities and ore generation written up: 5 tickets, 650k tokens. The mod API can do all four things asked about; three small gaps are worked around.
Files: planning/mods/rusty_nether_ores.parts/entities.md, planning/mods/rusty_nether_ores.parts/entities.features.json, planning/mods/rusty_nether_ores.parts/ore_gen.md, planning/mods/rusty_nether_ores.parts/ore_gen.features.json, planning/mods/rusty_nether_ores.parts/ore_gen2.md, planning/mods/rusty_nether_ores.parts/ore_gen2.features.json, planning/mods/rusty_nether_ores.tickets/entities.json, planning/mods/rusty_nether_ores.tickets/ore_gen.json, planning/mods/rusty_nether_ores.tickets/ore_gen2.json
STATUS: done
SPEC: planning/mods/rusty_nether_ores.parts/{entities,ore_gen,ore_gen2}.md
TICKETS: 5 tickets, 650k tokens (entities-tests-a, entities-tests-b, entities-armed-ore, entities-hellfish, ore_gen2-veins); keys depended on in other parts: blocks2-content
HOOKS: mod_api 26.4.1: declare_general_entity, entity_part_with_state, general_entity_tick, entity_join_level, living_damage_post, entity_invulnerability_check, register_entity_renderers, register_feature_type; host level_spawn_entity, level_explode, level_send_particles, level_set_block, level_destroy_block, mob_remove_goal, mob_add_goal, living_set_attribute_base
CORE: none
OPEN: 0
fleet-tickets CHECK=1: clean for these parts; the two problems left are ore_processing and config, which the other parts cover.
The API was read from its declarations, not run. The vein numbers are from a simulation of the original and of vanilla's formula written from memory, not of Horizon's own ore feature.

## Resolution

### 2026-12-27T22:44:04Z · @conductor

Entities and ore generation written up: 5 tickets, 650k tokens. The mod API can do all four things asked about; three small gaps are worked around.
