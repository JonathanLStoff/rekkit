---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:biome_gen-controllers
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-biome-symbols', '@mystcraft-contracts-biome', '@mystcraft-contracts-b']
---

# mystcraft: Biome controllers: single, tiled, native, sized

Single (one biome, min and max 1), tiled (two biomes alternate in 16-block squares by chunk parity, min and max 2), native (world type's own layout, min and max 0) and the five sized controllers Huge, Large, Medium, Small, Tiny (zoom steps 4, 3, 2, 1, 0; all min 3 and max 1000) using the seeded biome layer and zoom layers as described in biome_gen.md. Done: level 4 scenarios for each controller show the expected layout in a placed patch.

Size: ~180k tokens.
Covers: biome_controller_single, biome_controller_tiled, biome_controller_native, biome_controller_sized
Read first: spec World generation & resources
Java: symbol_BiomeControllerSingle#a, symbol_BiomeControllerCheckers#a, symbol_BiomeControllerNative#registerLogic, symbol_BiomeControllerLarge#computeGenLayers, symbol_BiomeControllerHuge#registerLogic, GenLayerBiomeMyst#a, GenLayerZoomMyst#a
Files: mods/mystcraft/hooks/src/worldgen/biome_controller.rs, mods/mystcraft/hooks/src/worldgen/biome_layers.rs
