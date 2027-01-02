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

# thaumrust_3: list the known biomes in src/worldgen/biomes.rs

infused.rs repeats the 38 biome names whose element is not air, because ROWS is private. A test checks that each has a row that is not air, but none notices a biome added to ROWS later. A pub fn giving the names would remove the copy.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-trades-2.
