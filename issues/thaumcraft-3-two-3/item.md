---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: two hooks tests read placed features by index and fail now that not_flat is first

hooks/src/glue/worldgen/silverwood.rs:229-230 reads placement[0] for the rarity filter: use [1]. hooks/src/glue/worldgen/infused.rs:266-267 reads placement[0] for the count and [2] for the height: use [1] and [3]. Better, also assert that [0] is thaumrust_3:not_flat. Rust, so not the content-author's.

## Resolution

### 2026-12-28T20:24:19Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the hooks tests pass; clay and stone golems in tc3-golem-loose-2.
