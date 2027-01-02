---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: obsidian-pressure-plates
labels:
- step:3
- mod:oxidized_pressure_plates
closed: 2026-12-28
closed_by: conductor
---

# oxidized_pressure_plates: the 8 plates are missing from the Redstone tab

The original lists the 8 plates in vanilla's Redstone tab (spec 2.6). Nothing puts them there: a creative_tab JSON can only make a new tab, and ticket 63 left it out.

Do: listen to `edit_creative_mode_tab_contents` for `minecraft:redstone_blocks` in mods/oxidized_pressure_plates/hooks/src/ and append the 8 plates in the order of planning/mods/oxidized_pressure_plates.contract/creative_tab.json. A unit test for the order.

Done: `make hooks-cargo` test and clippy pass, `make check-mods` passes.

## Comments

### 2026-12-28T15:45:25Z · @hook-engineer

[hook-engineer] done: The 8 plates are appended to vanilla's Redstone tab in the contract's order; not yet seen in the game.
Files: mods/oxidized_pressure_plates/hooks/src/lib.rs, mods/oxidized_pressure_plates/hooks/src/plate.rs
STATUS: done
HOOKS: edit_creative_mode_tab_contents -> for minecraft:redstone_blocks, appends the 8 plates (PLATES order, equal to creative_tab.json); other tabs untouched
GAPS: none
CHECK: make check-mods MOD=oxidized_pressure_plates pass; hooks-cargo test (7) and clippy pass; agent-gate pass. Unit tests cover the order and tab filter only; the tab was not opened in the game.

## Resolution

### 2026-12-28T15:45:25Z · @conductor

The 8 plates are appended to vanilla's Redstone tab in the contract's order; not yet seen in the game.
