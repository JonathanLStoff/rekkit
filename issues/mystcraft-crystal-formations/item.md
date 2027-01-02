---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:ore_gen-crystals
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-dense-ores', '@mystcraft-contracts-dense', '@mystcraft-contracts-b-5']
---

# mystcraft: Crystal formations (both kinds)

On a 1 in 8 roll per populated chunk (only when the populate flag is false), spot 8 to 23 blocks into the chunk. Base: from y 0 climb through air to the first air or water or lava block, base y is that minus 2, valid only if the base block is not air. One to three spokes: angle 15 to 155 degrees, length 6 to 12, tip z offset -3 to +3, each point a 7-block plus of crystal or glowstone. Instability 200 above three symbols. Done: level 4 scenario finds spokes of each block in a placed patch, all rising from the base.

Size: ~120k tokens.
Covers: crystals, glowstone_crystals, world_gen_hook
Read first: spec World generation & resources
Java: symbol_Crystals#registerLogic, symbol_GlowStoneCrystals#registerLogic, WorldGenMystCrystalFormation#a, WorldGenMystCrystalFormation#generateLine, WorldGenMystCrystalFormation#validLocation
Files: mods/mystcraft/hooks/src/worldgen/crystals.rs
