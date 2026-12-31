---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:structure_gen-chunk-caves-ravines
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-caves', '@mystcraft-contracts-b-32']
---

# mystcraft: Mystcraft caves and ravines: chunk carvers

Carve tunnels (1 in 15 chunks, up to 40 each, rare large caves) and ravines (1 in 50 chunks) through stone, dirt and gravel, never removing water or lava; skip ravines that meet water; below y 10 fill ravine space with lava. Done: level 4 scenarios for caves and ravines pass (carved space visible in a placed patch).

Size: ~120k tokens.
Covers: caves, ravines
Read first: spec World generation & resources
Java: MapGenCavesMyst#recursiveGenerate, MapGenCavesMyst#generateCaveNode, MapGenRavineMyst#recursiveGenerate, MapGenRavineMyst#generateRavine
Files: mods/mystcraft/hooks/src/worldgen/carvers.rs, mods/mystcraft/hooks/src/worldgen/mod.rs
