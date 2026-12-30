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

# thaumrust_3: no greatwood or silverwood in any hills or jungle: two original biomes have no current one

Low, needs a decision. domain-builder, then content-author for the two tree biome modifiers. src/worldgen/biomes.rs rows 'extreme hills edge' (aura 600, both flags) and 'jungle hills' (silverwood flag) list no current biome, so the trees CommonProxy#registerBiomes allows there never grow. Proposal: windswept_forest takes the edge's row and sparse_jungle the jungle hills' row.

## Resolution

### 2026-12-28T21:49:23Z · @conductor

In tc3-tower-desert.
