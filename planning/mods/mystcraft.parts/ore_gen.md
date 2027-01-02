# Mystcraft: ore and feature generation (part: ore_gen)

Version: 0.10.1.00 (decompiled folder `assets/decompiled/mystcraft-uni-1.4.7-0.10.1.00/`).

### Dense ores (symbol)
Class: `generation/symbols/symbol_DenseOres`, identifier "DenseOres", display "Dense Ores". Runs once per populated chunk, always (no chance roll). Each try: x = chunk x + nextInt(16), z = chunk z + nextInt(16), y = nextInt(top) (y from 0 up to top minus one, both ends as stated), then one vanilla-style ore vein (the vein generator, replacing stone only; that generator was not read here) at that spot. Tries run in this order:

| ore | tries | y range (inclusive) | vein size |
|---|---|---|---|
| coal ore | 10 | 0 to 127 | 16 |
| iron ore | 10 | 0 to 127 | 12 |
| gold ore | 4 | 0 to 41 | 12 |
| redstone ore | 6 | 0 to 20 | 12 |
| diamond ore | 4 | 0 to 20 | 12 |
| lapis ore | 4 | 0 to 20 | 8 |

Instability comes from the instability table (`InstabilityData.symbol.denseores`). The original fires a forge ore event after the veins; the port has no event, only the veins.
Decision (classic-bug-policy 16): dense ores stay as the original, including their density.

### Star fissure (symbol)
Class: `generation/symbols/symbol_StarFissure` and `world/gen/feature/WorldGenMystStarFissure`, identifier "StarFissure", display "Star Fissure". Runs only in the spawn chunk. One fissure per age: a 10 to 17 row, two-wide cut of the fissure block at ground level, and air above it up to y 128. Each row shifts by a random noise walk, so the cut is a jagged, bending line. The fissure block is `BlockStarFissure` (its own block, owned by the blocks part).
Decision: the original retries placement in a loop until one succeeds; the generator always succeeds on its first try, so the port places it once and never loops (classic-bug-policy 16: endless chunk-load loops are fixed).

### Crystal formations (symbols)
Classes: `symbol_Crystals` (identifier "CryFormCry", display "Crystals", block `BlockCrystal`) and `symbol_GlowStoneCrystals` (identifier "CryFormGlow", display "GlowStone Crystals", glowstone block). Both are the same routine with a different block.

Roll (per populated chunk, only when the populate flag is false): one nextInt(8); a result of 0 is a hit, 1 in 8. On a hit: spot x = chunk x + nextInt(16) + 8, z = chunk z + nextInt(16) + 8 (8 to 23 from the chunk origin). The y argument is ignored; the search starts at y 0.
Instability: 200 when the age already has more than three symbols, else 0.

Generator (`world/gen/feature/WorldGenMystCrystalFormation`, 118 lines), in order:
1. Find the base: start at y 0. While the block there is air, go up one (fail if y passes the world height). Then, while the block there is not water, not lava and not air, go up one. Base y = that y minus 2. The base is valid only if the block at base y is not air (water and lava count as valid).
2. Spoke count = 1 + nextInt(3) (1 to 3 spokes).
3. Each spoke, in order: angle (degrees) = 15 + 140 x nextFloat (15 to 155); length = 6 + nextInt(7) (6 to 12); tip x = base x + (int) (length x cos angle), tip y = base y + (int) (length x sin angle) (always upward, since the angle is 15 to 155 degrees), tip z = base z + nextInt(7) - 3 (a sideways offset of -3 to +3 in z; it is not a vertical offset). The (int) cast truncates toward zero.
4. Draw the spoke as a line from base to tip (line rule below). Each point of the line is drawn as a plus of 7 crystal (or glowstone) blocks: the point itself and one block in each of the six directions (x and z neighbours, and the blocks above and below).

Line rule (shared with the huge tree, see below): from A to B, the dominant axis is the one with the largest absolute delta (x first on a tie, then y, then z). Step s from 0 to that delta inclusive (in its sign). At step s the dominant coordinate is A + s; the other two coordinates are floor(A + s x delta_other / delta_dominant + 0.5).

Decision: crystals keep the original search and the one-to-three spokes; no other changes.

### Huge trees (symbol)
Symbol `symbol_HugeTrees` (identifier "HugeTrees", display "Huge Trees"). Runs in every populated chunk. There is no chance roll: one attempt per populated chunk. The attempt uses a new tree generator each time (so no tree height carries over between trees).
Spot: x = chunk x + nextInt(16) + 8, z = chunk z + nextInt(16) + 8 (8 to 23 from the chunk origin). y = the surface height at that column (the height map value: the first air block above the top solid block).

Generator: class `world/gen/feature/WorldGenMystBigTree` (347 lines). It places blocks through the base generator's block setter, which writes the block id and metadata unconditionally (the base class was not read; the port's setter must also write unconditionally, or the shape will differ). This symbol does not call the class's setter, so the defaults below are the ones used.

Fixed values: heightAttenuation 0.9; scaleWidth 0.2; leaf distance limit 3 (so 3 leaf layers per branch); trunk size 2 (a 2 x 2 trunk); crown branches per layer 4; height limit maximum 50. leafDensity (0.8) is set but never read by the shape code, so it is not ported. The fast square root in the class is a bit-level approximation; the port uses an exact square root (decision; not measured against the approximation).
Materials: logs are oak logs (id 17, meta 0), leaves are oak leaves (id 18, meta 0). Ground: grass (id 2) or dirt (id 3). Water (ids 8 and 9) is skipped downward.
Random: one nextLong from the chunk random seeds the tree's own random. Then, in order: height limit (one int), crown base offset (one int), two floats per crown branch, three ints per root. Ranges are uniform: nextInt(n) is 0 to n-1, nextFloat is 0 to just under 1.

Steps:
1. Height limit H = 20 + nextInt(50), so 20 to 69.
2. Ground: start at the spot's y. While the block below is water (8 or 9), move down one. The block below the final position must be grass or dirt, else the attempt fails. The walk only reads blocks in the spot's own chunk; leaving it fails. Trunk base T = the final position (the air block above the ground; the ground block is not changed).
3. Crown base B (y) = max(T_y, 128 - H - nextInt(16)). The crown top is at B + H - 1, so when the ground is low the crown top sits at about y 112 to 127.
4. Trunk height t = floor(0.9 x H). If t is below 25 (H below 28), the attempt stops here with nothing placed. Valid H is 28 to 69 (42 of the 50 values).
5. Crown nodes. First node (index 0): position (B_x, B + H - 3, B_z), trunk attach height B + t. Then for each crown layer i from H - 3 down to 0 (only layers with i at or above 0.75 x H produce nodes; the rest are skipped): R = 0.5 x H, d = |i - R|, f = 0.5 x sqrt(max(0, R^2 - d^2)) (f is the layer radius; it is widest at the bottom of the crown and narrows to the top). For each of 4 branches: a = 0.2 x f x (3 + u1), where u1 is a float; angle = u2 x 2 x 3.14159, where u2 is a float; node x = floor(a x sin(angle) + B_x + 0.5), node z = floor(a x cos(angle) + B_z + 0.5), node y = B + i, attach height = B + i - 2. A node is kept in list order. So the crown nodes sit at y from B + 0.75H up to B + H - 3, with radius up to about 0.8 f from the trunk.
6. Leaves: for every node at (x, y, z), three horizontal disks of oak leaves:
   - at y and y + 2: radius 2. A 4 x 4 square covering x-2 to x+1 and z-2 to z+1, minus its four corners: 12 leaves.
   - at y + 1: radius 3. A 6 x 6 square covering x-3 to x+2 and z-3 to z+2, minus its four corners: 32 leaves.
7. Trunk: four vertical columns of oak log at (T_x, T_z), (T_x+1, T_z), (T_x+1, T_z+1), (T_x, T_z+1), each from y T_y up to y B + t inclusive.
8. Roots: range = floor(t / 4). For c from 0 to range-1: start = (T_x + (c mod 2), T_y + 1, T_z + (1 if c >= 3 else 0)); end = (T_x + nextInt(9) - 4, T_y - nextInt(range + 1) - 3, T_z + nextInt(9) - 4). Draw a log line from start to end (line rule above, inclusive ends). Roots go down into the ground, at most 4 blocks sideways and 3 to range + 3 blocks down.
9. Branches: for every node in list order (node 0 included), draw an oak log line from (B_x, attach height, B_z) to the node's (x, y, z). The attach test (attach minus B at least 0.2 x H) always passes for these nodes, so every node gets a branch. Node 0's line runs straight up from the trunk top to B + H - 3, so the trunk reaches that height.
10. Write order: all leaves, then the trunk, then roots, then branches. Later writes overwrite earlier ones (so logs replace leaves where they cross).

Decisions:
- The crown's obstruction check in the original is a stub that always reports clear, so the port does no clearance check either: the tree writes through whatever is there (as the original does).
- Writes that land in a neighbouring chunk are kept as the original does; if Horizon cannot write into an unloaded chunk, the port skips only those blocks.
- The tree attempt is silent on failure, as the original is.

### Generic world feature symbol (API)
Class: `generation/symbols/symbol_WorldGen` (created through the symbol factory's `createSymbol(id, class)`). Runs any feature class the caller gives: 1 in 4 chunks, at a random spot, when the chunk is not already populated. Nothing in this build calls it with a feature, so the port keeps it as a dormant hook for later mods.

### Minable helper (unused)
`world/gen/feature/WorldGenMystMinable`: a blob-shaped vein of one block (replaces stone only). No symbol in this build constructs it: dead code in this version, not ported. The dense ores use the vanilla vein generator instead.

### Chunk generator lists consumed by other parts
Caves, ravines and library are in structure_gen; the layer chain in biome_gen.
