---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: nether-ores-8
labels:
- creative
- harness
- mod:rusty_nether_ores
- step:8
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: creative hellfish_netherrack

## Description

## Comments

### 2026-12-27T23:38:14Z · @hook-engineer

[hook-engineer] done: Hellfish netherrack is appended to minecraft:building_blocks; settings.rs no longer allows dead code.
Files: mods/rusty_nether_ores/hooks/src/hellfish.rs, mods/rusty_nether_ores/hooks/src/lib.rs, mods/rusty_nether_ores/hooks/src/settings.rs
STATUS: done
HOOKS: mod_api::Hooks -> edit_creative_mode_tab_contents -> appends one rusty_nether_ores:hellfish_netherrack to minecraft:building_blocks (Horizon carries it to Search)
GAPS: none
CHECK: make check-mods MOD=rusty_nether_ores pass; agent-gate pass; clippy --all-targets -D warnings pass; cargo test 51 passed. The unit test covers which tab gets which item, not the host lookup or the edit pushed; not seen in the game.
HELLFISH_HEALTH is now a constant in hellfish.rs's tests; the game reads the health from the entity type file.

## Resolution

### 2026-12-27T23:38:15Z · @conductor

Hellfish netherrack is appended to minecraft:building_blocks; settings.rs no longer allows dead code.
