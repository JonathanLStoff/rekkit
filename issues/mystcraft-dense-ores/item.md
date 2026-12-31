---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:ore_gen-dense-ores
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-biome-symbols', '@mystcraft-contracts-dense', '@mystcraft-contracts-b-5']
---

# mystcraft: Dense ores symbol

Per populated chunk, in this order: coal 10 tries y 0-127 vein 16; iron 10 tries y 0-127 vein 12; gold 4 tries y 0-41 vein 12; redstone 6 tries y 0-20 vein 12; diamond 4 tries y 0-20 vein 12; lapis 4 tries y 0-20 vein 8. Each try: x and z from the chunk origin plus nextInt(16), y = nextInt(top). Use core's ore vein helper. Done: level 4 scenario counts ore in a placed chunk within the original ranges.

Size: ~80k tokens.
Covers: dense_ores
Read first: spec World generation & resources
Java: symbol_DenseOres#registerLogic, symbol_DenseOres#genStandardOre
Files: mods/mystcraft/hooks/src/worldgen/dense_ores.rs, mods/mystcraft/hooks/src/worldgen/mod.rs
