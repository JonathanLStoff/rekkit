---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: magical saplings must cancel the oak template's growth and bone meal

For the magical_saplings.rs ticket. The saplings use minecraft:oak_sapling (dirt and farmland soil, no random offset). random_tick must return Flow::Cancel and is_valid_bonemeal_target Some(false), or they could grow as vanilla oaks.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket bl-saplings.
