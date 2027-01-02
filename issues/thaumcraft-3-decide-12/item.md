---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: decide where extreme hills edge and jungle hills live in current biomes

Current Minecraft merged both into windswept_hills and jungle, whose 1.4.7 rows have no silverwood flag. So no hills or jungle biome grows greatwoods or silverwoods, though the original's edge and jungle hills did, and the edge's aura of 600 is never used. A person could map e.g. windswept_forest to the edge and sparse_jungle to jungle hills: one-line changes in ROWS in worldgen/biomes.rs. The other rows without a current biome (desert hills, forest hills, mushroom island shore) equal their parent, so nothing is lost there.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
