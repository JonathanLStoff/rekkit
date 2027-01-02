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

# thaumrust_3: no firebat spawns in the nether_wastes scenario room

Scenario 'firebats spawn by themselves in the dark of a Nether biome, and not in plains' failed in both of two runs: 0 after 2400 ticks, expected 1 or more. 'firebat: spawns by itself in the Nether [b]' passes, so natural spawning works there. Cause not found: the fillbiome room in the overworld, or too short a wait.

## Resolution

### 2026-12-28T23:58:39Z · @conductor

Counted in game: firebats do spawn (5 to 141 piglins); the scenario needs a larger room.
