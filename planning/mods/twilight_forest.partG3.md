# Completes parts G2, H, I and J

Twilight Forust outline, part G3: feature grid spacing (Job 1), the ore pass note, and the settled points of the unverified list in parts H, I and J (Job 2). Source: `assets/decompiled/TwilightForest/twilightforest`. Behaviour in plain words; obfuscated vanilla names are replaced by their plain names from `target/fleet/slices/names-147.md`. Anything not read in this slice is marked **unverified**.

## 1. Feature grid spacing (Job 1)

### 1a. Layer chain, with the zoom count of each layer (GenLayerTF.makeTheWorld, read whole)

Two maps are built from the same seed. Layers are counted in zoom steps; one zoom doubles the resolution on each axis (GenLayerTFFeatureZoom, read in G2).

Biome map (`biomes` branch):
- base biomes: x1
- zoom 1000, zoom 1001: x2 each, so x4
- borders (1:1): x4
- zoom 1002, zoom 1003: x2 each, x16. This is the feature-aligned biome map (used by the minor-feature layer).
- zoom 1004, zoom 1005: x2 each, x64 (var13).
- river mix (1:1 with var13): x64 = var14. This is the layer the chunk manager reads with `>> 2` (TFWorldChunkManager lines 149-180), so one var14 tile = 4 blocks.
- voronoi zoom (layer 10) of var14: factor v. The reinsert layer below needs both inputs at the same resolution; its feature input has 8 zooms (x256), so 64 x v = 256 and v = 4. The voronoi class was not read: its factor 4 is **derived from the reinsert requirement, not read**.
- Result: index layer at 1 block per tile (the chunk manager reads it with block coordinates, lines 129-135).

Feature map (`features` branch):
- MajorFeatures: fills every tile with the major marker (GenLayerTFMajorFeatures line 14). No randomness.
- FeatureZoom x4 (seeds 1000..1003): x16.
- MinorFeatures (seed 700, reads var11, which is x16): candidates at x16 resolution.
- ClearMajorFeatures (seed 700), ClearMinorFeatures (seed 701): x16.
- FeatureZoom x4 (seed 1004): x256.
- ReinsertFeatures (seed 100): x256, 1 block per tile.

### 1b. Cell sizes in blocks

One base tile = 256 output tiles = **256 blocks = 16 chunks** per axis.
- Major cell = base tile = **256 blocks = 16 chunks**. Major markers sit at block (256i, 256j), which is the corner block of chunk (16i, 16j).
- Minor cell = x16 tile = 256 / 16 = **16 blocks = 1 chunk**. A minor marker sits at the corner block of its chunk.
- One zoom doubles the resolution, so it halves the cell size in blocks (x2 per axis, x4 cells per unit area). Four zooms: x16 per axis.

Why the major survives the zooms: each zoom copies the source tile to the top-left of its 2x2 block and writes 0 elsewhere. A source at (x/2, z/2) is marker only when both coordinates line up, so after 4 zooms (x16) markers sit at multiples of 16 cells, and after 8 zooms at multiples of 256 cells. The minor marker survives the same way, at the top-left of its 16x16 final block.

### 1c. Grid in chunks

- Major grid: every chunk with cx = 0 mod 16 and cz = 0 mod 16 is a major chunk. The grid is fixed; no randomness and no biome test decides it (MajorFeatures fills all tiles; reinsert keeps any marked tile).
- Minor grid: candidates at every chunk, then pruned (1d).

### 1d. Minor survival rule (MinorFeatures, ClearMajorFeatures, ClearMinorFeatures; read in G2, arithmetic here)

Per chunk (x16 cell):
1. Candidate: the tile is a feature tile already, or (chance 1/2 AND all 8 neighbours have the tile's own biome); the value is then a draw in [0, major id). A draw of 0 is dropped.
2. ClearMajor: a biome tile (0 < value < major id) becomes 0 if a major marker lies within offsets -4..+4 on both axes (9x9 window). A chunk survives this step only if x mod 16 is in 5..11 OR z mod 16 is in 5..11. Fraction surviving: 1 - (9/16)^2 = 175/256 = **68.4%**.
3. ClearMinor: a tile survives only if its value is strictly greater than every other value in the 7x7 window (offsets -3..+3), scanned rows z then x, writing back as it goes.
4. Spacing: two survivors cannot lie within 3 chunks of each other on both axes, because the larger one beats the other. So survivors are at Chebyshev distance **>= 4 chunks**, i.e. at most one minor per 4x4 chunks = 1 per 16 chunks. Upper bound: 10000 / 16 = **625 per 100x100 chunks**.
5. Estimate (not a bound): if every candidate's 8 neighbours match (q = 1/2), the chance a given chunk is the strict maximum of its 7x7 window is (1 - (1 - q)^49) / 49, about **1/49**. Multiplying by the 68.4% that survive ClearMajor gives about 0.0139 per chunk, so about **139 minors per 100x100 chunks** in a uniform-biome area. Real biome uniformity is lower, so expect less. The uniformity fraction is **unverified** (needs a biome map).

### 1e. Density by kind (per 100 x 100 chunks = 10000 chunks)

| kind | cell | rule | density | count in a 100x100 window |
|---|---|---|---|---|
| major | 16 x 16 chunks | fixed grid, one per cell | 10000 / 256 = **39.06** | 36, 42 or 49, depending on the window's offset mod 16 (6x6, 6x7, 7x7) |
| minor | 1 chunk, pruned | Chebyshev >= 4 | upper bound 625; estimate about 139 at full uniformity | **unverified** (depends on biome uniformity) |

### 1f. Which chunks get a structure, and what the minors do

- The structure check (`MapGenTFMajorFeature`, `TFFeature.getFeatureDirectlyAt`) asks the chunk manager `isInFeatureChunk`, which scans the 256 biome values of the chunk column for the **major** marker only (TFWorldChunkManager lines 213-228). So only major chunks can carry a structure. Minor chunks carry the minor biome and do not pass this check.
- Minor biome effects: the chunk provider treats minor and major biomes alike in its decoration and spawn lookups (ChunkProviderTwilightForest lines 511, 556). Minors affect decoration, not structures.
- Feature type for a major chunk: `TFFeature.generateFeatureFor` (G2 1c), seed = world seed + cx*25117 + cz*151121.
- Feature centre (`getNearestCenter`, G2): a major chunk is its own centre. The centre block offset inside its 16-chunk cell is **(8, 8) blocks inside the corner chunk** (chunk offset (0, 0) of the cell). Chunk centre = (cx*16 + 8, cz*16 + 8).
- Nearest-feature search (G2 1d) looks 1 to 3 chunks out. Each major therefore shapes terrain only within 3 chunks of itself; chunks 4 or more from every major get no hill or maze shaping.

### 1g. Procedure to program the grid (no other source needed)

1. For a chunk (cx, cz): major iff cx mod 16 = 0 and cz mod 16 = 0. Feature from G2 1c (seed S + cx*25117 + cz*151121).
2. Minor candidate per chunk: rule of 1d step 1 at chunk resolution (values in the x16 biome map, not the block map).
3. ClearMajor (1d step 2), ClearMinor (1d step 3, scan order z then x, write-back in place).
4. Minor marker = surviving chunk. Minors affect decoration only (1f).
5. Structure check: major chunks only.

### 1h. Ore pass (TFBiomeDecorator, read in G2 section 4d)

- The Twilight decorator sets no ore counts, sizes, tries or heights, and does not rescale heights. It calls the base decorator's ore routine as it is, so **no height scaling and no skipped ore** in the Twilight decorator.
- The vanilla 1.4.7 table (dirt 20 of 32 at 0-128; gravel 10 of 32 at 0-128; coal 20 of 16 at 0-128; iron 20 of 8 at 0-64; gold 2 of 8 at 0-32; redstone 8 of 7 at 0-16; diamond 1 of 7 at 0-16; lapis 1 of 6 centred at 16) lives in the base decorator. That class was not read in this slice (the Twilight decorator file was not located in this pass). The table is **unverified** against the source.

### 1i. Risk

The 16-chunk major grid and the 1-chunk minor cell come from layer arithmetic and the chunk manager's index use. The voronoi factor of 4 is derived, not read. Confirm once in a test world by checking that major chunks appear every 256 blocks.

## 2. Settled points from parts H, I and J (Job 2)

Each row: part, line in that part, settled answer, source.

| part | line | answer | source |
|---|---|---|---|
| I | 29 | Skeleton-room chains are iron bars, from bottom up to top (exclusive), at random cells that do not touch another chain. The hanging-chain helper (`decorateHangingChains`, `decorateOneChain`) is in ComponentTFTowerWing lines 799-811 and its block was not read: its block stays **unverified**. | ComponentTFTowerWing 333-341 |
| I | 54 | not settled | (not read) |
| I | 113 | Skeleton-room ring block: cobweb, placed on the wall ring at y = top - 1, skipping window and ladder cells. Cobweb is from the name table (`names-147.md`, derived by order, not anchored): treat as **tentative**. | ComponentTFTowerWing 343-351, names-147 |
| I | 114 | Zombie-room pillar, corrected: iron bars at bottom, a **wooden slab, meta 2**, at bottom + 1 (not a stone slab), and **soul sand** at bottom + 2 (the accent). Up to size - 1 tries. The brown-mushroom floor (1 in 5) is confirmed at line 359-360. | ComponentTFTowerWing 365-376 |
| I | 128 | Chandelier, settled in full: only if decoTop >= 8 and size >= 8. Centre column of fence at cy, a cross of fence at cy (centre, plus the four cardinal neighbours), and **torches** at cy + 1 on the four cardinal neighbours (not diagonal, as part I wrote). Fence column from cy up to decoTop - 2. cy = decoTop - rand(decoTop - 7) - 2. | ComponentTFTowerWing 777-797 |
| I | 220, 224 | not settled (TFTreasure contents) | (not read) |
| I | 247 | boss spawner position at the lich room: not settled | (not read) |
| H | 9, 31, 38, 48, 109, 126, 183, 196-208 | not settled (not read in this pass) | (not read) |
| J | 15 | not settled (door methods not read) | (not read) |
| J | 19 | not settled | (not read) |
| J | 53 | makeFullFloor: the first argument is a rotation and is **not used** by the body. The accent column is at x = size / 2, z from 1 to size - 2, with the final boolean set true (its meaning inside the base helper is **unverified**). The boss-trap call passes 3, 4, 4. | ComponentTFDarkTowerWing 329-332; ComponentTFDarkTowerBossTrap 60 |
| J | 157 | makeFullFloor accent column, settled as above. | ComponentTFDarkTowerWing 329-332 |
| J | 160 | Lounge centre block: **wooden slab, meta 9** (the "lever-like" block of the earlier pass is a slab). Two stair groups of three at (9, 4) or (7, 3) and a second pair at (5, 4) or (3, 3). Wing version. | ComponentTFDarkTowerWing 382-392 |
| J | 161 | Reappearing floor: confirmed as the tower device block, meta 0 (see G2 partJ). Not re-read. | (not re-read) |
| J | 187 | not settled (super call not read) | (not read) |
| J | 231 | Dead end, Main (the reappearing maze of the main tower): **no torch**. It places an accent pair at y + 1 on two cells, one chest at y + 2 (chest block, treasure table darktower cache), and the chest's facing from the dead-end side. The earlier "torch" is corrected away. | ComponentTFDarkTowerMain 470-498 |
| J | 242 | placeTreePlanter: centre block **dirt**; four pillars at the corners and four stairs at the sides (stair facings by rotation). Tree generator by type: 0 = vanilla generator class `aci(false)` (default), 1 = `aci(true, 3, 3, 3, false)` (variant), 2 = `abf(false)` (plain type), 3 = TFGenSmallTwilightOak. Type 4 is past line 840 and was not read. The vanilla classes keep their obfuscated names; their identity (oak, big oak, and so on) is **unverified**. | ComponentTFDarkTowerMain 811-840 |
| J | 259 | Dark tower cache is the treasure table `darktower_cache`; contents not read (unverified). | ComponentTFDarkTowerMain 478 |
| J | 260, 261 | chest tables and spawner lists: not settled | (not read) |

## 3. Oddities and bugs (new in this part)

- Part I line 114 names the zombie-room slab "stone"; the source places a wooden slab of meta 2. Port the wooden slab.
- Part I line 128 says the chandelier accents are diagonal; the source uses the four cardinal neighbours for the torches.
- Part J line 231 says a dead-end torch; the source places none. Port without a torch, or file a gap if the design needs one.
- The reinsert layer gives minors the minor biome, but the structure check reads only the major biome. A port that gates structures on "any feature biome" would put structures in minor chunks: keep the major-only gate.
- Minor survival depends on scan order (ClearMinor writes back into its input). Keep the z-then-x scan.
- Part I line 113's cobweb is from a name table derived by order (names-147). Confirm the block id before fixing the port.

## 4. Unverified (left after this slice)

- Spacing: the voronoi factor 4 (derived, not read); the minor density estimate (depends on biome uniformity).
- Ore table of the base decorator (1h).
- Parts H, I, J: rows marked "not settled" in section 2.
- Hanging-chain block (I 29), boss spawner position (I 247), door kinds and material ids (J 15, 19), tree type 4 (J 242).
