# Completes parts E and G

Twilight Forust outline, part G2 (feature grid, maze carving, Nagastone placement, chunk terrain, Naga courtyard, creatures). Source: `assets/decompiled/TwilightForest/twilightforest` (read with `make java-show`). Clean room: behaviour in plain words; obfuscated vanilla names are replaced by role labels. Anything not read in this slice is marked **unverified**. Where this part contradicts planning/mods/twilight_forest.partG.md, the source reading here wins and the difference is listed under "Corrections to part G".

## 1. Feature grid: which feature, centred where

Inputs: world seed S, chunk coordinates (cx, cz). Output: one feature id (table in part G, section 1) and a centre block.

### 1a. Is this chunk a feature chunk?

The check samples the biome map at the chunk corner block (cx*16, cz*16), not the centre. Steps (TFFeature.getFeatureDirectlyAt, read):
1. If the world's chunk manager is not the Twilight one, the answer is "No Feature".
2. Otherwise ask the chunk manager `isInFeatureChunk(cx*16, cz*16)`. If true, the feature is the manager's `getFeatureAt(...)`; if false, "No Feature".

### 1b. The layer chain that makes the feature map (GenLayerTF branch, read per class)

Each layer works on a tile map. "Marker" = the major-feature marker biome id; "minor marker" = the minor-feature marker id. A tile of value 0 means "no feature here".

1. MajorFeatures (GenLayerTFMajorFeatures): fills every tile with the major marker. No randomness.
2. FeatureZoom x4 (GenLayerTFFeatureZoom, seeds base+0..3): each zoom doubles resolution. Source tile (x>>1, z>>1) is copied to the top-left of each 2x2 output block; the other three cells become 0. So a sparse marker grid stays sparse; its spacing in blocks is unchanged by each zoom.
3. MinorFeatures (GenLayerTFMinorFeatures, seed 700): keeps any tile that already is a feature. For other tiles: with probability 1/2 (random 0 or 1 == 0) and only if all 8 neighbours equal the tile's own biome, the tile becomes a value from a random draw in [0, marker id) (the value is then replaced by the minor marker in step 7). Otherwise 0.
4. ClearMajorFeatures (GenLayerTFClearMajorFeatures, seed 700): for a tile that is a real biome (value > 0 and below the marker id): it becomes 0 if any tile in the 9x9 window **centred on it** (offsets -4..+4) is the major marker; otherwise it keeps its biome. Marker tiles and 0 tiles pass through unchanged.
5. ClearMinorFeatures (GenLayerTFClearMinorFeatures, seed 701): for a real biome tile below the marker id: it survives only if its centre value is strictly greater than every other value in the 7x7 window centred on it (offsets -3..+3). Each result is written back before the next tile is read, so later tiles see earlier results.
6. FeatureZoom x4 again. Seeds and caller (part G gives 1004 and four passes) are **unverified**: GenLayerTF.makeTheWorld was not read in this slice.
7. ReinsertFeatures (GenLayerTFReinsertFeatures, seed 100): input A = the base biome map, input B = the feature map from steps 1-6. Where B > 0: output the major marker if B is the major marker, else the minor marker. Where B is 0: output A, with a negative A replaced by the plain Twilight Forust biome id.

Spacing in chunks: **unverified**. The code above fixes the ordering and the rules; the block size of one layer tile is set by the biome layer base (not read here), so the spacing in chunks cannot be derived from this slice. Check it once in a test world before fixing the grid size.

### 1c. Feature from seed and chunk (TFFeature.generateFeatureFor, read in full)

1. Biome at the chunk centre (cx*16+8, cz*16+8) decides the overrides.
2. Random source: seed `S + cx*25117 + cz*151121` (64-bit). `r = nextInt(16)`, 0..15.
3. Overrides, checked in this order:
   - glacier biome: Glacier Maze (no structure).
   - lake biome: Quest Island (no structure).
   - enchanted forest biome: Quest Grove.
   - fire swamp biome: Hydra Lair.
   - clearing or clearing-border biome: Labyrinth.
   - dark forest biome and `r % 3 == 1` (r = 1, 4, 7, 10, 13): Dark Tower. Other r fall through to the table.
4. Table on r (all other biomes):

| r | feature | chance |
|---|---|---|
| 0-6 | Small Hollow Hill | 7/16 |
| 7-9 | Medium Hollow Hill | 3/16 |
| 10 | Large Hollow Hill | 1/16 |
| 11-12 | Hedge Maze | 2/16 |
| 13 | Naga Courtyard; Hydra Lair if the centre biome is swamp | 1/16 |
| 14-15 | Wizard Tower | 2/16 |

Note for the port: the table is a plain switch on r; r is not reduced for the biome except the dark-forest rule.

### 1d. Nearest feature search (TFFeature.getNearestFeature, read)

Rings radius 1, 2, 3 around (cx, cz), square rings including the centre chunk at radius 1. In each ring, scan x then z from -rad to +rad; the first chunk whose feature has size == rad is the answer. Nothing found: "No Feature". The second variant (getNearestFeatureIncludeMore) takes the first chunk in the ring scan that is not "No Feature", without the size test.

### 1e. Worked example (one grid cell, arithmetic only)

Chunk (cx, cz) = (5, -3):
- Corner block for the feature check: (80, -48).
- Centre block for the biome: (88, -40).
- Random seed offset: 5 * 25117 + (-3) * 151121 = 125585 - 453363 = -327778. The random seed is S - 327778.
- r = first nextInt(16) of a random source seeded with S - 327778. The value of r for a given world seed is **unverified** (needs a seed; not computed here).
- Example with a plains centre biome: r = 4 gives Small Hollow Hill (chance 7/16); r = 10 gives Large Hollow Hill; r = 13 gives Naga Courtyard.
- Chunk (0,0) uses offset 0; chunk (1,0) offset 25117; chunk (0,1) offset 151121.

### 1f. Feature cache

TFFeatureCache and TFFeatureCacheData (chunk x, chunk z, byte feature id, byte status): **unverified**; not read in this slice. The rule in 1a uses the manager directly.

## 2. Maze carving (TFMaze, read in full: structures/TFMaze.java)

### 2a. Grid model

- A maze of W x D cells is stored as a raw grid of (2W+1) x (2D+1) values. Cell (x, z) is raw (2x+1, 2z+1). Raw (even, even) = posts. Raw (odd, even) and (even, odd) = walls between neighbours.
- Raw values: 0 = solid; 1 = visited cell during carving (open); 2 = wall opened by carving (open); 5 = room (open); 6 = door (open, drawn as a door). Any non-zero value is open for the world pass.
- Out of bounds reads return the minimum integer (OOB).
- Wall between neighbours: east of (x, z) is raw (2x+2, 2z+1); west is (2x, 2z+1); south (+z) is (2x+1, 2z+2); north (-z) is (2x+1, 2z).

### 2b. Carving algorithm (recursive backtracker, rbGen)

Start at (sx, sz) by calling the generator (generateRecursiveBacktracker). In each call on a cell:
1. Mark the cell as visited (value 1).
2. Count the unvisited neighbours (value 0) in the order east (+x), west (-x), south (+z), north (-z).
3. If the count is 0, return (this is the backtrack).
4. Pick a random index rn in [0, count). Walk the four directions in the same order, decrementing rn at each unvisited neighbour; the neighbour where rn reaches 0 is chosen.
5. Open the wall between the cell and that neighbour: value 6 (door) with probability doorRarity (default 0.0, so never by default), else value 2.
6. Recurse into the chosen neighbour.
7. Call the same cell again twice (the two re-entries). Each re-entry marks the cell visited again and looks for any remaining unvisited neighbour, so the cell keeps carving until it has none left. Backtracking is the return from the recursion.

Rooms and exits (read, used by other structures):
- Room of 3x3 cells (carveRoom1): raw block of 5x5 set to 5 around (rx, rz); the four cell-to-cell links are set to 0 (wall); a link 3 further out is set to 5 if the next raw cell is inside the grid.
- carveRoom0: marks the cell and its four neighbours and their walls as room (5).
- add4Exits: four raw border cells set to 5 at the middle of each side (hx = W+1 for the x side, hz = D+1 for the z side).

### 2c. Cell to block mapping (copyToWorld, read)

- Pitch: one maze cell takes evenBias + oddBias blocks (defaults 1 + 3 = 4) in each horizontal direction. Raw index x maps to world offset x/2 * pitch (integer division).
- Defaults: oddBias 3, evenBias 1, tall 3 (wall height), head 0 (blocks above the wall), roots 0 (blocks below ground).
- Each solid raw cell (value 0) writes blocks:
  - (even, even) = post: a column of `tall` wall blocks at the post position (and `head` blocks above, `roots` below). If the maze type is 4 and the post passes the tree test, a canopy tree is generated instead.
  - (even, odd) and (odd, even) = wall segment: evenBias x oddBias blocks of the same column stack, running along the wall direction.
  - (odd, odd) = cell interior: nothing written (open air).
- Wall block: maze stone, meta 2; root block: maze stone, meta 0. Head and door blocks default to nothing.
- Cells with a non-zero raw value write nothing in copyToWorld; they are open passages.

### 2d. copyToStructure (the component version)

Same mapping, with two changes: (a) when evenBias > 1, the origin moves back by one block on both axes; (b) each block goes through the component's clip box and is placed with the random wall-variant rule (wall variant block with the variant rarity; default rarity 0, so the wall block is always used). Raw value 6 (door) writes door blocks in the wall segment instead of wall blocks.

### 2e. Carving to the world (carveToWorld, read)

Same mapping, but it clears blocks instead of writing them: open raw cells (non-zero) clear the stack at the post, the wall segment (both directions, `oddBias` blocks), or the cell interior (the full oddBias x oddBias area), for `tall` blocks each. Solid cells are untouched.

### 2f. Torches (placeTorches and shouldTorch, read)

- Torch candidates are (even, even) posts with raw value 0 (solid post).
- Condition: the four raw neighbours of the post are in bounds, at least one of east/west is non-zero, and at least one of north/south is non-zero (the post sits on an open corridor junction). Then a random draw with rarity 0.75 (torchRarity) must succeed.
- Placement: the block at height `worldY + 1` above the post is replaced by a torch (meta 0), only if that block currently is the wall block. So the torch sits on the second course of the post.
- copyToStructure does the same at `dy + 1` through the component.

### 2g. Pillars and trees (read)
- Pillar: optional (pillar block id -1 by default, so off). Pillar test shouldPillar: needs a block id other than -1 and the same junction rule as the torch test.
- Canopy tree on a post (type 4 mazes only): shouldTree is true at the maze border or at a junction, otherwise a 1-in-50 random draw. The tree is generated by the canopy tree generator (TFGenCanopyTree, not read: **unverified**).

## 3. Nagastone placement (BlockTFNagastone, lines 1-79, read)

Meta: low 2 bits = orientation; bits 2-3 (value & 12) = piece type. Read in this slice: the type at placement.

Constants (texture indices used by this block): left 64, right 65, cross section 66, front 67, top tip 68, top long 69, bottom tip 70, bottom long 71, left down 72, right down 73, left up 74, right up 75, tip left 76, long side 77, tip right 78, turn top 79. The block's base hardness is 1.5 and resistance 10; the render id comes from the proxy (client-only).

Placement (the hook that runs when a player places it), in order:
1. `type = meta & 12`.
2. Body-fit attempt: runs only when type is not 0 (the test is `type <= 0 || body fit fails`). If the body fit succeeds, nothing else is done.
3. Head-fit attempt: runs only when the body fit was not used and type is 0 (`type != 0 || head fit fails`). If the head fit succeeds, nothing else is done.
4. Otherwise compute the facing from the placing player's piston-style orientation: pitch/yaw result 0-1 -> direction 2; 2-3 -> direction 1; 4-5 -> direction 0.
5. If type > 0 and direction is 0 or 1, and the block below is this block -> type 4 (body joined from below); if the block above is this block -> type 8.
6. If type is 0, 4 or 8: direction = the general facing from the player yaw (determineOrientation).
7. If type > 0 and direction is 2 and exactly one horizontal neighbour connects: type = 4 (if the orientation code was 0) or 8 (otherwise), direction = that connection.
8. If type is 12: the type-12 connection rule (line 79 onward) applies; not read here (**unverified**, belongs to part G section 11).

Corrections to part G section 11: part G says a type-0 head tries the body fit first. Lines 39-42 show the reverse: type 0 never calls the body fit; it tries only the head fit. The body fit is tried for types 4, 8 and 12. Part G's joining rule therefore applies to types 4, 8, 12 only; the head rule applies to type 0.

Item forms: part G lists item meta 1 for piece meta < 4 and 13 otherwise. Item meta 1 = type 0 (head); item meta 13 = type 12 (middle). The place hook uses the type of the placed stack, so a head placed from item meta 1 goes through step 3.

### 4a. Terrain shape (ChunkProviderTwilightForest.generateTerrain and makeLandPerBiome, read)

- Density grid: 4x4 blocks horizontally and 8 blocks vertically per cell; a 5x5 grid of biome-weighted samples per chunk column plus a 9-sample vertical axis (0..128). Density is interpolated trilinearly.
- Solid where density > 0; below sea level and not solid = water; otherwise air.
- Sea level 32; world height 128 (TFWorld constants read: SEALEVEL 32, WORLDHEIGHT 128, MAXHEIGHT 256).
- Noise fields (all 3D unless marked): noise1 and noise2, horizontal and vertical scale 684.412, 16 octaves each; noise3 scale 684.412/80 (x), /160 (y), /80 (z), 8 octaves, used as a 0..1 selector: `(noise3/10 + 1)/2`, clamped, and the result is a linear blend of noise1/512 and noise2/512. 2D noise6, scale 200, 16 octaves, gives the biome offset term. noise5 (scale 1.121, 10 octaves) is computed but not used in this function.
- Biome blending: the biome fields D and E are read here as "height offset" and "height scale". Over a 5x5 neighbourhood with weights 10 / sqrt(d^2 + 0.2), a neighbour whose offset is higher than the centre's has its weight halved. Blended scale `f1 = 0.9*E + 0.1`; blended offset `f2 = (4*D - 1)/8`.
- Biome term `d2`: noise6/8000; negative values scaled by 0.3; then `d2*3 - 2`. Negative: halved, clamped to -1, divided by 1.4 then 2. Positive: clamped to 1, divided by 8.
- Vertical falloff per sample k (0..8): `d3 = f2 + 0.2*d2`, scaled by 9/16; centre `d5 = 4.5 + 4*d3`; `d7 = (k - d5) * 12 * 128/128 / f1`, times 4 when negative. Density = blended noise minus d7. The result goes to -10 over the top 3 samples (linear taper). So below the centre level the column is solid and above it is air.

### 4b. Surface pass (replaceBlocksForBiome, read)

- Bedrock: at y <= rand(5) (0..4), stone-noise independent random layer.
- Surface depth k = int(stoneNoise/3 + 3 + rand*0.25) per column, with the column's stone noise at scale 0.03125*2.
- Top block and filler block come from the biome's two surface block fields. If k <= 0, the top becomes air and the filler stone. At y in [sea-4, sea+1] the biome's normal top and filler apply.
- Below sea level with an air top: ice if the biome's temperature field is below 0.15, otherwise water.
- Filler count `l` counts down from k; when a sand filler reaches zero the layer is set to a random 0..3 count of sandstone.

### 4c. Hill and maze shaping (raiseHills, read)

- Only the nearest feature (within radius 3, 1d) is used. Diameter `hdiam = (size*2+1)*16`. Per column: `hheight = int(cos(dist/hdiam * pi) * hdiam/3)`, dist = distance to the nearest feature centre block.
- Hollow hills (Small, Medium, Large) and Hydra Lair: fill ground up to the terrain + hheight with stone (replacing air and ice); `hollow = hheight - 4 - size` (Hydra Lair takes the larger of this and a second cosine on a 1.5x radius). Hollow floor at `sea - 3 - hollow/8` (Hydra Lair: sea level). Air is carved between floor and floor + hollow.
- Hedge Maze, Naga Courtyard, Quest Grove: boundary `(size*2+1)*8 - 8`. Beyond the boundary the squish factor is `(distance - boundary)/8`. Ground is pulled to sea+1 blended by squish: stone fills below it where air or water, air is carved above.

### 4d. Ore and decoration pass (TFBiomeDecorator, read)

- Entry: the nearest feature has decorations on -> underground pass + surface pass (the surface pass ends by calling the base decorator); otherwise underground pass + ores only.
- Underground pass (read): 12 plant-root tries at y=64; 20 wood-root tries at y random 0-63; 50 cave-water tries at y 4-27; 3 hanging-berry tries at y=64.
- Surface pass (read): 1/24 chance of one hollow tree; 1/6 chance of one random feature; canopy trees `canopyPerChunk + rand(2)`, each a mushroom canopy (chance set per biome), a canopy tree, or (1/24) a huge canopy tree; lakes `lakesPerChunk`; lava pool with chance `lavaPoolChance`; mycelium blobs `myceliumPerChunk`; mangroves `mangrovesPerChunk`. Every try: x and z uniform in [chunk+8, chunk+24), y = the top solid block.
- Ore pass: **the ore counts, vein sizes, tries and height ranges are not in this file.** The ore step is a call to the base (vanilla) decorator's ore routine. The TF decorator sets no ore values, so the vanilla 1.4.7 ore table applies (unverified; the base decorator was not read).

### 4e. Feature marker (addFeatureMarker, read)

For a chunk that is a feature chunk (1a): blocks 0, 1, 2 at the chunk corner column are set to bedrock; their meta values hold the feature id (low nibble in block 0, high nibble in block 1) and the value 1 in block 2. Used by the port to recover the feature after a reload.

## 5. Naga courtyard blocks (ComponentTFNagaCourtyard, lines 1-330 read)

Blocks by role (the letters C to H of part G are not named in the source; here the block is named directly):
- Floor: 1/3 of columns get a **double slab** (vanilla, meta 0) at y=0; of those, 1/20 get a **slab** (vanilla, meta 0) at y=1. The other 2/3 get **grass** at y=0 and nothing above. Part G said "water" for the other 2/3; the source places grass.
- Walls (4 edges, y 0..3): **stone bricks** (vanilla) with meta rand(3) per cell.
- Wall cap (y=4, all edge cells): **slab** (vanilla) meta 5.
- Nagastone accent: the table in part G section 7 (verified against lines 43-216; the mod 11 fall-through is real).
- Pillars: 20 at (2 + rand(89), 2 + rand(89)), i.e. 2..90; seeded from world seed + box minX * minZ. Each pillar:
  - Base: 8 **slab** (vanilla meta 0) in the 3x3 around the shaft at y=1 (centre left free).
  - Shaft: 8 cells of stone bricks (rand meta 0-2) at the centre. From the second cell up: 1/2 chance of a **vine** (vanilla) on one side (vine meta 8, 2, 4 or 1 by side); else 1/4 chance of a **firefly block** (TF) meta 0 on one side.
  - Cap at shaft top (y+8): 3x3 **slab** meta 0, centre meta 5.
- Boss spawner: TF boss spawner block, meta 0, at (47, 2, 47).
- The component places no fence, no hedge and no other block types; the fence, hedge and stone brick pattern in the request are not in this component (**unverified** whether they are in another component).

## 6. Creatures in the spawn lists (TFFeature lines 1-293 read; entity class headers read)

Identities are **inferred**, not confirmed. The vanilla classes are obfuscated and their renderers/base classes are not in the decompile. Evidence used:
- TF subclasses: EntityTFSwarmSpider extends the spider class (qp); EntityTFTowerBroodling extends Swarm Spider; EntityTFMazeSlime extends the slime class (qo); EntityTFMiniGhast extends Tower Ghast; EntityTFRedcap, Kobold, Fire Beetle extend a common base (qj, **unverified** which vanilla base); EntityTFWraith extends a base (ma, unverified).
- Weights and groups compared with the default vanilla 1.4.7 monster list (Spider, Zombie, Skeleton, Creeper, Slime at weight 10 group 4-4; Enderman at weight 1 group 1-4). **Vanilla values are from memory, not from this source: unverified.**

| obf. | uses | inferred identity | basis |
|---|---|---|---|
| qp | hill1, hill2, underground | Spider | Swarm Spider extends it; level 1 hollow hill list names Spider |
| qo | underground | Slime | Maze Slime extends it; slime at 4-4 (the labyrinth uses the separate Maze Slime class) |
| qd | wizard (1, 1-4), hill3 (1, 1-4), labyrinth, underground, dark tower (2, 1-4) | Enderman | weight 1, group 1-4 matches the vanilla entry |
| qr | hill1, underground, wizard tower | Zombie | level 1 hollow hill mob list names Zombie |
| qn | hill2, hill3, underground, wizard, dark tower | Skeleton | level 2 hollow hill list names Skeleton |
| qc | hill2, hill3, labyrinth, underground (1), dark tower, wizard (1) | Creeper | level 3 hollow hill list names Creeper; low confidence |
| qb | hill3, labyrinth (10, 4-4) | unmatched weight-10 mob, likely Cave Spider | no default vanilla class left for it; **unverified** |
| ph | dark tower water list (10, 4-4) | Squid | default vanilla ocean entry; **unverified** |
| ow | ambient list of every feature (10, 8-8) | unverified vanilla ambient class | class name only |

Twilight classes named in the lists (readable): Death Tome, Fire Beetle, Kobold, Maze Slime, Mini Ghast, Minotaur, Pinch Beetle, Redcap, Redcap Sapper, Slime Beetle, Swarm Spider, Tower Broodling, Tower Ghast, Tower Golem, Wraith. Their renderers were not read: **unverified** which renderer belongs to which vanilla base.

Dark tower has a second spawn list (index 1) with Tower Ghast at (10, 1-4); the water list uses the squid candidate above.

## Corrections to part G
- Section 11, head rule: type 0 uses the head fit only; the body fit is for types 4, 8 and 12 (see section 3 above).
- Section 2, clear layer: the clear-major rule uses a 9x9 window centred on the tile, not a forward window (see 1b step 4).
- Section 2, minor layer: now read (1b step 3). Part G marked it as not read.
- Section 2, "getNearestCenter": the code is now read (TFFeature lines 200-213): it returns the block (x*16+8, z*16+8) of the first chunk in the same ring scan as 1d whose feature size equals the ring radius, else (0, 0). Consistent with part G.
- Section 7 (Naga floor): the 2/3 of columns that get no double slab get **grass** at y=0, not water (ComponentTFNagaCourtyard lines 26-28).
- Section 7 (pillar base): the base is **slab** (vanilla, meta 0), not block F; the cap is slab with centre meta 5.
- Section 7 (letters): part G's letters C to H do not match the source. Use the block names in part G2 section 5.

## Oddities and bugs
- The minor-feature layer writes a random value in [0, marker id) and relies on the reinsert step to turn it into a minor marker. A draw of 0 is dropped as "no feature". Keep the same two-step rule in the port.
- Clear-minor writes back into its input window, so its result depends on scan order. Keep the scan order (rows z, then x).
- Maze door value 6 is written only when doorRarity > 0; the default is 0 (no doors from carving).
- Carving sets the visited mark to 1, which is also an open value; after carving every visited cell is open, as intended.
- The type-0 head rule in part G contradicted the source (see corrections).
- Unverified: spacing in chunks (1b), the random result for a given seed (1e), feature cache (1f), chunk terrain (4), courtyard block letters (5), creature identities (6), canopy tree generator (2g), type-12 rule (3, step 8).
