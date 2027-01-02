---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:ore_gen-star-fissure
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-dense-ores', '@mystcraft-contracts-dense', '@mystcraft-contracts-b-5']
---

# mystcraft: Star fissure in the spawn chunk

Once, in the spawn chunk: a 10 to 17 row bending two-wide cut of the star fissure block, air above it to y 128, placed without any retry loop. Done: level 4 scenario finds the fissure block in the spawn chunk.

Size: ~90k tokens.
Covers: star_fissure
Read first: spec World generation & resources
Java: symbol_StarFissure#registerLogic, WorldGenMystStarFissure#a, WorldGenMystStarFissure#generateNoise
Files: mods/mystcraft/hooks/src/worldgen/star_fissure.rs
