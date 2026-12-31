# Mystcraft: biome generation (part: biome_gen)

Version: 0.10.1.00 (decompiled folder `assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00/`).

### Biome symbol (one per biome)
Class: `generation/symbols/symbol_Biome`. Each biome the age may use is a symbol: its identifier is the biome's own name, its display name is the name split into words plus " Biome" (for example "Desert Hills Biome"), and its words are "Nature", "Nurture", "Encourage" and the biome name. It registers a biome selector that hands the biome to the controller, and sets the age's average ground level from the biome's height and depth values: 64 plus half of (height + depth) times 128.

### Biome controllers (how biomes are laid out)
Each controller is a symbol that decides which biome each column gets. The chosen biomes come from the biome symbols in the age.
- `symbol_BiomeControllerSingle` ("BioConSingle", display "Single Biome"): one biome everywhere; it takes the first biome in the list and clamps its rainfall and temperature to 1.0. Min and max biome count 1.
- `symbol_BiomeControllerCheckers` ("BioConTiled", display "Tiled Biomes"): two biomes alternating in 16-block squares (chosen by the parity of the chunk's x plus z). Min and max biome count 2.
- `symbol_BiomeControllerNative` ("BioConNative", display "Native Biome Controller"): uses the world type's own biome layout (the vanilla chunk manager); no biomes are chosen. Min and max biome count 0.
- `symbol_BiomeControllerHuge`, `Large`, `Medium`, `Small`, `Tiny` ("BioConHuge", "BioConLarge", "BioConMedium", "BioConSmall", "BioConTiny"; display "Huge Biomes" and so on): all five register the same large-biome controller class with zoom steps 4 (Huge), 3 (Large), 2 (Medium), 1 (Small), 0 (Tiny). Huge is the largest patches, tiny the smallest. Bounds (checked in the shared class, which none of the five overrides): min 3 biomes, max 1000 biomes, for all five alike. The age-builder needs at least 3 chosen biomes for any of them.
- Sized controller layer chain (shared by all five, zoom z = 4, 3, 2, 1 or 0): a seed layer, then a zoom layer applied z + 1 times (`world/gen/layer/GenLayerZoomMyst`), then the biome layer (`world/gen/layer/GenLayerBiomeMyst`, a seeded random pick from the allowed list of chosen biomes), then z more zoom layers, then a final voronoi-style zoom (smoothing) pass. Biomes stay in fixed patches, never repeated noise. Seeds used: 1, 2000, 1000 (+ i for the i-th zoom), 200 (biome layer), 10 (voronoi).

### Biome layer
`world/gen/layer/GenLayerBiomeMyst`: for each cell, picks an index into the allowed biomes list with the layer's random source. Each allowed biome is equally likely.

### Zoom layer
`world/gen/layer/GenLayerZoomMyst` (100 lines): doubles the resolution of a layer, choosing among neighbouring cells with the seeded random, used by the large controller chain.

### Decisions
- Biome count bounds (min and max) are what the age-builder uses to ask for a valid selection; the native controller asks for none.
- Average ground from the biome's height values is kept as the original (age instability is kept as the original per planning/classic-bug-policy.md 16).
