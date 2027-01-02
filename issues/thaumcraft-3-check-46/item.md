---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: check golems/lid.rs, items/tools.rs and items/world_wands.rs for lists that lose entries in regions

lib.rs calls their ticks in level_tick_post for each region too (lid from golem_screens). They are outside this ticket's paths and I did not read them.

## Resolution

### 2026-12-29T05:26:05Z · @conductor

Checked or fixed by tc3-last-small.
