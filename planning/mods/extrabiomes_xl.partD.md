# ExtrabiomesXL 3.11.0 outline, part D: world generation (summa and cautia worldgen)

Source: `assets/decompiled/ExtrabiomesXL-universal-1.4.7-3.11.0`, packages `extrabiomes.module.summa.worldgen` (tree, flora and generator classes) and `extrabiomes.module.cautia.worldgen` (quicksand). Written in our own words. No code is quoted. Block roles are given as words; the original block identifiers are not needed for the port.

Conventions used below:
- "try" = one attempt at a random spot inside the call.
- "empty" = air. "solid" = any non-empty block.
- "soil" = the tree-soil whitelist (grass or dirt, plus whatever the soil registry adds).
- Ranges such as 6-9 are inclusive. `rand(n)` is a uniform integer in 0..n-1.
- Coordinates in a generator are chunk origin (block coordinates) plus `rand(16) + 8` unless stated.

Coverage gaps are listed at the end. Items marked unverified were not confirmed in the Java.

---

## 1. Trees

### 1.1 Acacia (WorldGenAcacia)
- Height: 6 + rand(4) = 6..9 trunk blocks.
- Preconditions: base y >= 1 and y + h + 1 <= 256; the block under the base must be soil; the base must be at y < 256 - h - 1.
- Room check, layers y .. y+1+h: clearance radius is 0 at the base layer, 2 in the top two layers, 1 otherwise. Any solid that is not leaves, not wood and not grass/dirt blocks growth. Out-of-range heights also block.
- Ground: the soil block under the base becomes dirt.
- Canopy, layers from y-3+h to y+h (4 layers). Layer radius r = 4, 3, 2, 1 from bottom to top (distance from top 3,2,1,0 gives r = 1 - d, so d = -3..0 gives r = 4..1). Each cell in the square of radius r is a leaf if it is air or replaceable, except corner cells (|dx| = r and |dz| = r): corners get a leaf only with 50% chance and never in the top layer.
- Trunk: h blocks from y upward; replaces air and leaves only (not grass, dirt or other solids).
- Blocks: leaves = acacia leaves (default vanilla leaves, meta 0); trunk = acacia log (default vanilla log, meta 0); both swap to the mod's blocks when the mod's custom blocks are present.
- Order: check room, make soil dirt, leaves, then trunk.

### 1.2 Autumn tree (WorldGenAutumnTree)
- Height: 4 + rand(3) = 4..6.
- Preconditions as acacia (base >= 1, top <= 256, soil under base). Room check uses the same layer/clearance rule as acacia, but grass is also tolerated in the clearance (it is only a bar on non-grass solids).
- Ground: base soil becomes dirt.
- Canopy, layers y-3+h .. y+h. Radius = 1 - floor(d/2) with d = -3..0 gives radii 2, 2, 1, 1 (bottom to top). Corner rule as acacia (50% in non-top layers).
- Trunk: h blocks, replaces air and leaves.
- Blocks: leaves are one of four autumn colours (brown, orange, purple, yellow); each is a vanilla leaves block meta 0 unless the custom block exists. Trunk is vanilla log with meta 1 (birch-type) unless set otherwise by the static setter.
- The class has a static setter for the trunk block and metadata; the port should expose it as a config value.

### 1.3 Big autumn tree (WorldGenBigAutumnTree, extends the autumn tree)
Uses its own RNG seeded from the caller's random; this is a branched tree built from leaf nodes.
- Height limit: heightLimit = 5 + rand(heightLimitLimit). heightLimitLimit defaults to 12, so 5..16. A setter `a(double, ...)` sets heightLimitLimit = int(p * 12) and leafDistanceLimit = 5 when p > 0.5 (default leafDistanceLimit 4). Which caller passes p is unverified.
- Trunk height H = int(0.618 * heightLimit), forced to heightLimit - 1 if it reaches heightLimit.
- Leaf-node candidates: count per layer = int(1.382 + (density * heightLimit / 13)^2), density 1.0, minimum 1. For heightLimit 5..16 this is 1 or 2 per layer.
- Walk the layers from the top (y0 + heightLimit - leafDistanceLimit) down to 0. Layer size S(d) for d = layer offset from the bottom of the crown: if d < 0.3 * heightLimit, no nodes; otherwise the value is half an ellipse height (heightLimit/2 centre), so the crown is widest mid-height. Candidates are placed at a random angle at radius S * scaleWidth * (rand float + 0.328), at the layer's height.
- A candidate is kept only if the straight line from the candidate back to the trunk is clear (only leaves may be in the way), and if a second line from the trunk to a point (candidate height minus 0.381 * horizontal distance, clamped to the trunk top) is clear too. Kept candidates store (x, y, z, base y).
- Leaves: each leaf node grows a column of leafDistanceLimit layers (4 by default) starting at the node height. Layer radii in the column: 2 at the first and last layer, 3 in the middle layers (for limit 4: 2, 3, 3, 2). Each layer is a filled disc (distance test with +0.5 offsets, so it is round) that replaces air and replaceable blocks with leaves.
- Trunk: one straight log column from the base to base + H, meta 0 (the static trunk setter sets it).
- Branches: for each leaf node whose height above base is >= 0.2 * heightLimit, draw a log line from the trunk to the node base. Log meta here carries direction bits: +4 when the line runs along x, +8 when along z (the wood's axis).
- Blocks: leaves = autumn leaves of the chosen colour; wood = vanilla log meta 0 (trunk) with axis bits on branches.
- Unverified: the valid-location check of the big tree is not in the outline (it is in the truncated part of the class); assume room check plus soil under base, as the small tree.

### 1.4 Custom swamp tree (WorldGenCustomSwamp)
- Start: walk down while the block under the start is of the water material (the tree sits in the water column's bottom). The water material check is unverified as water; it is a liquid.
- Height: 10 + rand(4) = 10..13.
- Room check, layers y .. y+1+h: clearance radius 0 at base, 1 in the middle, 3 in the top two layers (wider than acacia). A non-empty, non-leaves block blocks growth unless it is one of the two water-type blocks and the layer is the base layer; water above the base fails. (The original also has a dead bounds test; it never fires.)
- Requirement: the block under the base must be grass or dirt and y < 256 - h - 1. Base becomes dirt.
- Canopy, layers y-3+h .. y+h. Radius = 2 - floor(d/2) gives radii 3, 3, 2, 2 bottom to top. Corner rule as acacia (50% in non-top layers). Leaves replace empty or replaceable blocks.
- Trunk: h blocks from y; replaces empty, leaves and the two water-type blocks.
- Vines: after the trunk, for each leaf cell of the crown (same radius box as the canopy) and each of the four horizontal sides with empty air beyond: with 1/4 chance, hang a vine on that face. A vine goes at the neighbour cell and extends downward through empty cells for up to 4 more blocks. The face bit codes are: west neighbour (x-1) = meta 8, east (x+1) = meta 2, north (z-1) = meta 1, south (z+1) = meta 4.
- Blocks: leaves = vanilla leaves meta 0; trunk = vanilla log meta 0; vine = vanilla vine.
- Order: base descent, room check, soil to dirt, canopy leaves, trunk, vines.

### 1.5 Fir (WorldGenFirTree)
- Height: 24 + rand(8) = 24..31.
- Preconditions: soil under base; base >= 1; top <= 256; base < 256 - h - 1. Room check uses the leaves-only rule: any non-empty non-leaves block in the crown box blocks growth (grass not tolerated).
- Two random parameters for the shape: j = 1 + rand(12) (the bare trunk length before leaves start, from the base up to j layers) and l = 2 + rand(6) (maximum leaf radius, 2..7).
- Crown: layers from the top (y + h) down to y + (h - j). Radius starts at l1 = rand(2) (0 or 1) at the top. Each layer is a square of radius l1 with corners excluded when l1 > 0 (a single block when l1 = 0). Leaves replace empty and replaceable blocks. Then the radius grows by 1 each layer; when it reaches the cap j2 it resets to 0 or 1 (first reset 0 or 1 is chosen by a flag, later resets to 1) and the cap j2 rises by 1 each reset, to a maximum of l. The silhouette is a stepped spire.
- Trunk: h - rand(3) blocks from y upward; replaces empty and leaves.
- Blocks: leaves = fir leaves (vanilla leaves meta 1, pine type) unless the custom block exists; trunk = vanilla log meta 1 (spruce type) or the fir log.
- Ground: base soil becomes dirt.

### 1.6 Huge fir (WorldGenFirTreeHuge)
- Height: 32 + rand(16) = 32..47. j = 1 + rand(12) (bare trunk layers), k = h - j (crown stop), l = 2 + rand(9) (max radius 2..10).
- Room check: layers y .. y+1+h; radius 0 below j, else l. Each column must be inside a loaded chunk; any non-leaves non-empty block blocks growth.
- Requirement: soil under the base (the 2x2 footprint is the base) and y < 256 - h - 1.
- Trunk footprint: 2x2 at (x,z), (x-1,z), (x,z-1), (x-1,z-1). Each quadrant is a different log block (NE, NW, SE, SW) with meta 1 (default), all customisable. Base soil under all four becomes dirt.
- Crown: layers from y + h down to y + h - k. Start radius l1 = rand(2), same growth and cap rule as fir (cap starts at 1, increments per reset up to l). Each square of radius l1 with corners excluded when l1 > 0 places leaves at four positions per cell: (x, z), (x-1, z), (x, z-1), (x-1, z-1). Each only replaces empty or replaceable blocks, and only inside loaded chunks.
- Trunk: h - rand(3) layers of the 2x2 quadrant logs from y upward; replaces empty and leaves.
- Blocks: leaves = fir leaves (vanilla leaves meta 1); logs = vanilla log meta 1, one per quadrant.

### 1.7 Redwood (WorldGenRedwood)
- Height: 32 + rand(30) = 32..61. j = 1 + rand(12), k = h - j, l = 2 + rand(6) (max radius 2..7).
- Preconditions: base >= 1, top <= 256, soil under base, base < 256 - h - 1.
- Room check: layers y .. y+1+h, radius 0 below j, else l. Any leaves block blocks growth; other solids (logs, stone) do not. (Opposite of fir, which forbids non-leaves.)
- Ground: 2x2 base under the trunk becomes dirt (same footprint as huge fir).
- Crown: layers from y + h down to y + h - k. Start radius l1 = rand(2); same growth/cap rule as fir with cap starting at 1 and rising to l. The 2x2 leaf pattern as in the huge fir, placing only into empty or replaceable blocks.
- Trunk: h - rand(3) layers of the 2x2 quadrant logs (meta 1, four quadrants), replacing empty and leaves.
- Blocks: leaves = redwood leaves (vanilla leaves meta 0 unless the custom block); logs = vanilla log meta 1.

### 1.8 Legend oak (WorldGenLegendOak)
Large spreading oak with branches that bend. The outline below covers the parts we read; the last lines of the bend table are unverified.
- Requirement: soil under the base. No room check.
- Parameters: h = 3 + rand(4) (3..6), size = 15 + rand(25) (15..39, used as branch length).
- Ground: 2x2 dirt under the base footprint (x,z), (x-1,z), (x,z-1), (x-1,z-1).
- Trunk: 2x2 logs (four quadrant blocks, customisable) from y to y + h inclusive (h + 1 layers).
- Leaf node: a cluster around a point (x,y,z). At layer y: positions with offsets dx,dz in -3..3, excluding (|dx|=3 and |dz|=3), (|dx|=3 and |dz|=2), (|dx|=2 and |dz|=3) and the centre. At layers y-1 and y+1: positions with |dx| < 3 and |dz| < 3, excluding (|dx| = 2 and |dz| = 2). Only empty cells get leaves.
- Crown: from the top of the trunk, the grow routine runs for all 8 bend pairs (x direction in {straight, right, left} and z direction in {straight, right, left}, minus straight-straight). For each pair it runs three branch walks: primary, inside, insideSmall, all with the same starting point and bend pair.
- Primary branch (length = size): start offset of 2 in the bent axis (+2 for right, -2 for left). Start acuteness LOOSE: y rises by 1 with 1/4 chance per step. At length = size/3 acuteness becomes TIGHTER (rise 1/2 chance), at 2*size/3 TIGHT (rise every step). Each step places a branch log, a leaf node with 1/3 chance (always on the last step), moves x and z by the bend rule, and with 1/4 chance spawns a secondary branch of length size/2 - length/2.
- Bend rule for a step: straight axis moves by rand(3)-1 (-1, 0, +1); right moves by rand(2) (0 or +1); left moves by -rand(2).
- Inside branch (length 2*size/3): y rises every step. Branch log each step; leaf node with 1/3 chance or on the last step; bend move; secondary branch with 1/6 chance when length > size/3, of length size/3 - length/3.
- Insidesmall branch (length size/3): same as inside, secondary with 1/6 chance when length > size/6, length size/6 - length/6.
- Secondary branch: two sub-branches (branch 0 and 1), each walking up to the given length. Each step rises 1 with 1/2 chance, places a branch log, leaf node with 1/4 chance or on the last step, and moves on the axes as the bend pair dictates (with the second sub-branch going the opposite way on the bent axis). The exact axis table for the diagonal bend pairs is unverified (lines 300-330 of the class were not read).
- Blocks: trunk = four quadrant logs; branch = branch-type log (customisable, vanilla log by default); leaves = leaves.
- Order: ground, trunk, then the 8 bend pairs in loop order.

### 1.9 Root (WorldGenRoot), used by the flower generator
- 10 tries per call. Try offset: x + (rand8 - rand8), y + (rand4 - rand4), z + (rand8 - rand8). Offsets are triangular, not uniform: range -7..7 horizontally, -3..3 vertically, centred.
- If the spot is empty and the block can be placed there: column length n = 1 + rand(rand(3) + 1), i.e. 1..3 with probabilities about 0.61, 0.28, 0.11.
- Each cell of the column is placed only if the block can be placed there (no soil check beyond that). Metadata is the root flower's type.

### 1.10 Tiny cactus (WorldGenTinyCactus), used by the flower generator
- 10 tries, same offsets as root. If empty spot: column length n = 1 + rand(rand(3)+1) as root.
- Cell rule: a cell is filled only if the block under it is sand, or is the mountain ridge biome's top block (unverified which id that is). Because the first placed cell is now a cactus, the next cell in the column sees cactus under it and is not placed. Net effect: about one cactus block per try, on sand or ridge top. This is an oddity, see below.

### 1.11 Wasteland grass (WorldGenWastelandGrass)
- 128 tries. Column offsets: x + (rand8 - rand8), z + (rand8 - rand8).
- Surface search: from the heightmap top at that column, step down while the block is not a "surface" block (block with the surface flag, unverified exact rule); then one up.
- If the spot is empty and the grass block can be placed there, place the grass with the configured meta.

### 1.12 Cat tail (WorldGenCatTail)
- Generator: 20 tries per chunk in green swamp (only that biome). Each try picks a random spot and y = heightmap.
- Class: descend from y while the block is empty or leaves (down to y = 0), then one up. Then 20 tries: offset x + (rand4 - rand4), z + (rand4 - rand4), so -3..3.
- Requirement per try: the spot is empty and at least one horizontal neighbour one block below is a water-material block.
- Height: 1 + rand(rand(1) + 1) = always 1 block. One cat-tail block is placed, if it can be placed there (no metadata).

### 1.13 Leaf pile (WorldGenLeafPile)
- Descend from y while the block is empty or leaves (to y = 0). Then 128 tries: offset x + (rand8 - rand8), y + (rand4 - rand4), z + (rand8 - rand8).
- Place the leaf-pile block where the spot is empty and the block can be placed (so it sits on a surface).

---

## 2. Flora and generators

Each generator is an `IWorldGenerator`. Every chunk, it uses the biome at the chunk's corner. Note the bug in the biome lookup: several generators use chunkX for both coordinates (see oddities). Items below list biome, tries per chunk, and the placed feature.

### 2.1 FlowerGenerator (all flower types)
Chunk origin is shifted to block coordinates. Each call uses x = origin + rand16 + 8, y = rand(128), z = origin + rand16 + 8.
- Autumn woods: 2 calls of autumn-shrub metadata flowers (64 tries each); also 2 calls of toadstool metadata flowers in autumn woods, snowy rainforest, temperate rainforest, tundra.
- Green hills: 3 iterations, each one orange flower call and one white flower call (64 tries each).
- Green swamp: 1 hydrangea call (64 tries); 5 root calls (10 tries each) in green swamp and redwood lush.
- Mountain ridge: 50 + 12 = 62 tiny-cactus calls (10 tries each).
- Savanna: 15 purple flower calls (64 tries each).
- Metadata flower try: offset x + (rand8 - rand8), y + (rand4 - rand4), z + (rand8 - rand8). Place the flower with its metadata where the spot is empty and the flower block can be placed (flower soil rule comes from the flower block itself).

### 2.2 CatTailGenerator
- Green swamp only: 20 tries per chunk (see 1.12).

### 2.3 LeafPileGenerator
- Green swamp, mountain ridge, redwood lush, woodlands: 2 calls per chunk, each 128 tries (see 1.13).

### 2.4 LegendOakGenerator
- Rarity 100 (1 in 100 chunks): biome ids for the plain/forest-like set (two base biomes plus forested hills, forested island, rainforest).
- Rarity 1000 (1 in 1000 chunks): two other base biomes (names unverified).
- If the roll hits: x = origin + rand16 + 8, z = origin + rand16 + 8, y = heightmap top; call the legend oak tree (1.8).

### 2.5 MarshGenerator (marsh biome only)
- 127 grass walks and 256 dirt walks per chunk.
- Grass walk: x = origin + rand16 + 8, z likewise, y starts at 0. For y from 0 to 62, the column is checked for non-empty and empty states; the check direction is unverified (see oddities). On the empty branch the walker tries the four horizontal sides for an attachable face and places marsh grass with a face-bit metadata. On the other branch it shifts the column by rand4 - rand4 in x and z.
- Dirt walk: same shape, dirt block, column fixed at (origin + 8, origin + 8) because the random range is 1 (so every dirt try is on the same column). Y runs from 0 to 61. On the empty branch the column jumps to origin + 16 in x and z.
- Port note: a clean reimplementation of this is code, not data. The result is a column of grass and dirt laid along the marsh floor.

### 2.6 MountainDesertGenerator
- Mountain desert biome only, 1 in 1000 chunks: a desert well at x = origin + rand16 + 8, z likewise, y = heightmap top + 1. The well class is unverified (vanilla-like desert well).

### 2.7 MountainRidgeGenerator
- Mountain ridge biome only.
- Oasis pass: 1000 tries per chunk, each at x = origin + rand16 + 8, z likewise, y = the surface value at that column (top of the world at x,z). Oasis (1.x below) runs at each try.
- Emerald pass: 3 + rand(6) = 3..8 single emerald ore placements; x = origin + rand16, y = rand(28) + 4 (range 4..31), z = origin + rand16. Replace only if the block there is non-empty and is replaceable stone-type; the block becomes emerald ore (single block, no vein).
- Silverfish-type vein: 7 tries per chunk; x, z as above, y = rand(64); each try is a vein of 8 blocks of a stone-like block (its id unverified; the mod's silverfish stone).

#### Oasis (WorldGenOasis)
- Requirement: the block at (x,y,z) must be water-material (the surface liquid), else no effect.
- Radius r = rand(5) + 2 (2..6). Disc of radius r in x,z (a*a + b*b <= r*r).
- Vertical band y-2 .. y+2 in each disc column: a block is converted to grass when it is sand, one natural block (id unverified, call it block A), one natural block (id unverified, block B), or the mountain ridge top block; everything else stays.
- Net effect: a grassy rim around the water.

### 2.8 VanillaFloraGenerator
- Extreme jungle: 50 vine tries per chunk at y = 64, x = origin + rand16 + 8, z likewise (vanilla vine placement; each try is a single vine attempt).
- Melon: with 1/48 chance per chunk in extreme jungle, mini jungle, temperate rainforest, or two other biomes (names unverified): one melon patch at x = origin + rand16 + 8, y = rand(128), z likewise. The patch is 64 tries (offset x: ±7, y: ±3, z: ±7); each try places a melon block where the spot is empty, the block below is grass, and the plant-check of the melon-type block passes (check block unverified).

### 2.9 Quicksand (cautia, QuicksandGenerator and WorldGenQuicksand)
- Mini jungle biome only. Attempts per chunk: 1 (the random count is 1 + 0 + 0 = always 1, and the inner random is always 0).
- Spot: x = origin + rand16 + 8, z likewise, y = heightmap at (x,z) + 1.
- Class: descend while the cell is empty or not solid, down to y = 3. Then the block must be grass or sand (else fail).
- Support check: for every column within 2 blocks (5x5), if both the layer one below and two below are empty, fail. The pit needs solid ground for the full radius 2.
- Carve: 3x3 columns, 3 layers deep (y-2 .. y), replaced by quicksand. Replace unconditionally (no check on existing block beyond the support test).

---

## 3. What vanilla can do as pure data, and what needs code

Vanilla-style features in the modern world (random patch with tries and spread, disk, lake, ore vein, tree with trunk and foliage placer):

Pure data (feature list, no code):
- Flowers: all 8 flower types (metadata flowers and hydrangea), as random patches with the configured tries and biome lists. Each patch is one feature.
- Wasteland grass: random patch with surface predicate and grass block, 128 tries.
- Melon patch: random patch, 64 tries, placed on grass; the melon block is vanilla.
- Emerald ore: ore feature, 3..8 count, size 1, y 4..31, replacing stone.
- Silverfish-type vein: ore feature, size 8, count 7, y 0..63, replacing stone.
- Desert well: vanilla desert-well feature in modern worlds, rarity 1/1000 per chunk.
- Vines (extreme jungle): vine random patch, 50 tries at y 64.
- Huge fir, redwood: 2x2 trunk giant trees (modern mega spruce / mega pine shape) are close; crown shape differs (see below).
- Fir: spruce-type foliage placer, height 24..31 (height range is data; the crown rule is code-ish).
- Autumn tree and acacia: oak-type and acacia-type foliage placers exist in modern; the radius rules differ (radii 2,2,1,1 for autumn; 4,3,2,1 for acacia; corner probability 50%). Data gets close, exact crown needs a custom placer.
- Root and tiny cactus: random patch with column length 1..3 and a predicate (sand or ridge top for cactus; any placeable for root). Two patches, column lengths need the column feature or a custom placer (the column rule is the cause).
- Cat tail: random patch on a water-adjacent predicate, height 1.
- Leaf pile: random patch, 128 tries, surface predicate.

Needs code:
- Legend oak (branch walks, bend pairs, leaf nodes): no vanilla equivalent. Port as a custom tree feature.
- Big autumn tree (leaf-node layout, branch lines with axis bits, random heightLimit): custom feature.
- Custom swamp tree (water base, vines on faces, descent): custom feature with a water predicate and vine hanging.
- Marsh grass and dirt (column walkers with side-bit metadata): custom feature.
- Oasis (disc replacement of several block types): custom feature.
- Quicksand (3x3x3 pit with 5x5 support test): custom feature (a disk of replacements does not give the pit).
- Mountain-ridge oasis pass with 1000 tries per chunk: data would be a random patch of the oasis feature; the oasis itself is code.

---

## 4. Oddities and bugs

1. Biome lookup uses chunkX for both coordinates in FlowerGenerator, CatTailGenerator, LeafPileGenerator, LegendOakGenerator and VanillaFloraGenerator (the biome at (x,x) instead of (x,z)). Recommendation: use the corner (x,z) in the port; this changes biome gating near diagonals. MarshGenerator and QuicksandGenerator use chunkZ correctly.
2. Tiny cactus column: the first placed cactus makes the next cell's floor cactus, so only one block is placed per try. Recommendation: keep one block per try (matches the original result) or document it as the intended behaviour; do not make the full column unless asked.
3. Custom swamp and huge fir: a bounds test uses AND where OR is meant (a height test never fires). Recommendation: do the correct bounds check (height 0..255) in the port; the effect is nil in practice because the earlier check covers the base.
4. Redwood room check fails on leaves but allows logs and stone; fir fails on everything but leaves. Recommendation: keep both rules as written; they are the classic shape.
5. Marsh walkers: the empty-versus-solid test direction is unverified (we did not confirm world.c means "is air"). If it means "is air", the marsh walker replaces solid blocks with grass and dirt on the sides of stone. Recommendation: verify in game against the original, then port as seen.
6. Autumn tree trunk metadata 1 (birch-type) and fir/redwood trunk metadata 1 (spruce-type) follow the vanilla log metadata values; they are not the same wood family as the names. Recommendation: use the metadata values as stated here; they set the wood look.
7. Legend oak crown walk for diagonal bend pairs in the secondary branch: unverified (class lines 300-330 not read). Recommendation: read those lines before finalising the port.
8. Cat tail and root use "1 + rand(rand(n)+1)" column lengths; the outer random is consumed even when n = 1, so the random sequence is not uniform. Recommendation: match the consumption if seed-level parity matters; otherwise use the same distribution.
9. Vanilla flora melon-patch check and the mountain-ridge oasis "surface" height use the world's top-solid function (unverified name); the port must use the same surface definition or oases appear shifted by one block over water.

---

## 5. Coverage and gaps (for the orchestrator)

Read: all tree classes (acacia, autumn, big autumn lines 1-330 with the setter, custom swamp, fir, huge fir, redwood, legend oak lines 1-260 and 261-300), root, tiny cactus, wasteland grass, cat tail, leaf pile, marsh dirt, marsh grass, oasis, metadata flowers, quicksand, all nine generators (flower, cat tail, leaf pile, legend oak, marsh, mountain desert, mountain ridge, vanilla flora, quicksand).

Not read or not confirmed (mark unverified in the port):
- Big autumn tree's valid-location check (behind the truncated part of the class).
- Legend oak lines 300-330 (diagonal bend table) and the BRANCH and LEAVES blocks' defaults for the legend oak.
- Identities of several block and biome ids (water-type, sand alias, the biome-top id, the silverfish stone id, the two natural blocks in oasis, the two biomes in the melon list, the two biomes in the legend-oak rarity 1000 list). Names in this part are roles, not ids.
- The desert-well class and the surface helper used in mountain-ridge.
- Whether world.c means "is air" in the marsh walkers.

No textures in this slice (world generation only). Tree and flora textures belong to the blocks outlines in other parts.
