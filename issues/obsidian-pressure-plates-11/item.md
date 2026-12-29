---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: obsidian-pressure-plates
labels:
- mod:oxidized_pressure_plates
- step:8
- story
blocked_by: ['@obsidian-pressure-plates-10']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: 8 Harness

## Description

## Comments

### 2026-12-28T18:08:11Z · @conductor

make e2e-mod on 0141a82c (0.1.5): 6343 actions run, 0 skipped, 1890 s; creative menu 8/8, placement 8/8, item use 36/36, neighbours 78/78, recipes 14/14, all contract scenarios pass. Exit 3: only Horizon 241c96ae1f61's own 4 warnings (ambient_entity_effect, three wgpu @invariant), which it logs with no mods. Next: the same steps with the other 11 mods loaded.

### 2026-12-28T19:46:44Z · @conductor

All mods: a game with the code of all 12 mods of this branch (native-050b304-35c30ac9cbac), this mod's whole plan played beside the other 11 (run_part.py --with; the other mods' own steps were not played): 6799 actions, 3206 s, 8/8 blocks, 14/14 recipes, every scenario passes. 15 log lines, none of this mod: Horizon's own 4 warnings, the known entity-parts thread warning (horizon-parts-thread), rustpower_2 (in_enchanting_table names rustpower_2:disjunction, rustpower_2:vorpal, which do not exist there) and example_mod (ender_tune.json: serializer example_mod:frequency_tune not registered). Horizon 241c96ae1f61 broken: only those warnings (horizon-four-warnings).
