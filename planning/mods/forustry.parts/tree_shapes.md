# Forustry part: tree_shapes (arboriculture/worldgen, 1.7.10 NEW source)

Source: assets/decompiled/forestry_1.7.10-4.2.16.64 (NEW wins). The slice has 47 classes: 35 species generators,
4 base classes (WorldGenArboriculture, WorldGenTree, WorldGenTreeVanilla, the Direction enum inside Arboriculture),
8 block-type helpers (BlockType*, TreeBlockType*, ITreeBlockType). Calls read: WorldGenBase, Tree, TreeGenome,
TreeDefinition (setLeaves, setLogBlock, constants), GrowthProvider (canGrow, hasRoom, checkArea), TreekeepingMode,
BlockUtil.isReplaceableBlock, TileTreeContainer, TileSapling and TreeGenHelper callers (lines only).
Not read: GrowthProvider.hasSufficientSaplings, the TreekeepingMode subclasses, TileSapling tick chance.

### Tree Shapes: notation

Read this once; every table row below uses it.

- `H` = tree height (see base). `G` = girth (genome GIRTH). `B+r(V)` = base height B plus `rand(V)` (world RNG nextInt(V)).
- `rf` = nextFloat, `rb` = nextBoolean, `rand(n)` = nextInt(n) from the world RNG. Draw order matters for parity only.
- `T(h, v=p, lean=d:a)` = generateTreeTrunk(height h, girth G, vine chance p, lean direction d, lean amount a). Tops are the cells at y = h-1.
- `c y:r` = adjusted cylinder at absolute height y, one layer thick, radius r **plus G**. Suffix `N` = replace NONE (place only into air), `S` = SOFT (air or replaceable), `A` = ALL. Default in a row is N unless the Java call is the 5-argument form, which is S. Rows mark each call.
- `k(cx,cy,cz; r)` = plain sphere, radius r NOT adjusted, centre given raw (not centred). `cen(y,x,z)` = getCenteredAt: centre shifted +0.5 on x and z when G is even.
- `o(cen(y,x,z); r; w,h; p)` = ring (generateAdjustedCircle): radius r NOT adjusted, width w (ring thickness), height h, chance p per cell (a random draw per cell visited).
- `Br(y0; sY, sXZ; R; n; p)` = generateBranches: start at height y0, spreadY sY, spreadXZ sXZ, radius R, count n, chance p (default 1.0). Returns branch ends (x,y,z) that were placed.
- `S(p, m)` = generateSupportStems: chance p, max height fraction m.
- `V(p)` = vine chance p on each trunk cell (addVines: four neighbour tries, W, E, N, S in that order).
- `P` = trunk pods (generatePods) run when the trunk call runs and tree.allowsFruitBlocks() is true.
- `m` after a layer name = a float computed in the row (for example `m=H/6.0`). `floor(x)` on a divide of ints is integer division.
- Every `c` call inherits the girth; a ring or sphere never does.

### Tree Shapes: species map

35 constants in TreeDefinition map to one generator each (constant line -> return line -> class). Group is the
shape family (see the five group headings).

| Species constant (line) | Class | Group |
|---|---|---|
| Oak (78) | WorldGenOak | columns |
| DarkOak (110) | WorldGenDarkOak | columns |
| Birch (142) | WorldGenBirch | columns |
| Lime (172) | WorldGenSilverLime | branch_rings |
| Walnut (195) | WorldGenWalnut | branch_rings |
| Chestnut (221) | WorldGenChestnut | branch_rings |
| Cherry (249) | WorldGenCherry | branch_rings |
| Lemon (275) | WorldGenLemon | spheres |
| Plum (299) | WorldGenPlum | spheres |
| Maple (323) | WorldGenMaple | branch_heavy |
| Spruce (346) | WorldGenSpruce | branch_rings |
| Larch (377) | WorldGenLarch | columns |
| Pine (400) | WorldGenPine | branch_heavy |
| Sequioa (422) | WorldGenSequoia | supported |
| Gigant (448) | WorldGenGiganteum | supported |
| Jungle (480) | WorldGenJungle | supported |
| Teak (512) | WorldGenTeak | branch_rings |
| Ipe (533) | WorldGenIpe | branch_heavy |
| Kapok (556) | WorldGenKapok | supported |
| Ebony (579) | WorldGenEbony | spheres |
| Zebrawood (603) | WorldGenZebrawood | supported |
| Mahogony (627) | WorldGenMahogany | supported |
| AcaciaVanilla (653) | WorldGenAcaciaVanilla | columns |
| Acacia (682) | WorldGenAcacia | branch_heavy |
| Padauk (703) | WorldGenPadauk | branch_heavy |
| Balsa (725) | WorldGenBalsa | columns |
| Cocobolo (748) | WorldGenCocobolo | branch_rings |
| Wenge (769) | WorldGenWenge | branch_rings |
| Baobab (791) | WorldGenBaobab | spheres |
| Mahoe (825) | WorldGenMahoe | branch_heavy |
| Willow (848) | WorldGenWillow | supported |
| Sipiri (873) | WorldGenGreenheart (return line 876) | spheres |
| Papaya (897) | WorldGenPapaya | spheres |
| Date (921) | WorldGenDate | columns |
| Poplar (946) | WorldGenPoplar | columns |

Note: the Sipiri constant returns WorldGenGreenheart. No other constant returns it. Keep the Java mapping as it is.
Groups: columns 8, spheres 6, branch_rings 8, supported 7, branch_heavy 6 = 35.

### Tree Shapes: base

**Entry.** `WorldGenArboriculture.generate(world,x,y,z,forced)`: (1) spawnPods = tree.allowsFruitBlocks(); (2) leaf =
TreeBlockTypeLeaf(owner of the TileTreeContainer at x,y,z, or null); (3) wood = TreeBlockTypeLog (facing UP);
(4) preGenerate (height, girth, start coords); (5) unless forced, if !canGrow -> return false (no tree; the RNG
for height was already drawn in step 4); (6) generate(world) (the species body). Returns true.

**Height and girth.** `WorldGenTree.preGenerate`: height = determineHeight(B, V):
base = B + rand(V); height = round(base * tree.getHeightModifier() * treekeeping.getHeightModifier(genome, 1.0)),
clamped to [4, 80]. `getHeightModifier()` = genome HEIGHT allele float (Tree.java 185). Treekeeping base returns 1.0
(TreekeepingMode 41); other modes are not read here. girth = genome GIRTH integer (Tree.getGirth, no RNG).
`modifyByHeight(val, min, max)` = clamp(round(val * heightMod * treekeep), min, max); only Baobab uses it.

**Growth gate (canGrow).** Tree.canGrow -> GrowthProvider.canGrow: (a) hasRoom: off = (G-1)/2; every cell with
x in [x-off, x+G-2off), y in [y+1, y+H+2), z in [z+off, z+G) must be air or BlockUtil.isReplaceableBlock;
(b) growth condition is not HOSTILE; (c) hasSufficientSaplings (not read). Forced growth skips the gate.

**Replaceable blocks (BlockUtil.isReplaceableBlock).** vine, tallgrass, deadbush, snow layer, or any block whose
material is flagged replaceable (the vanilla Material.isReplaceable set, which includes air-like and plant
materials; not enumerated here).

**Replace modes (addBlock, WorldGenArboriculture 238).** Position is local + (startX, startY, startZ).
- ALL: always placed, overwriting.
- SOFT: placed when the target is air or replaceable.
- NONE: placed only when the target is air (world.isAirBlock).
A refused block returns false. Callers with `break` stop on false (branch growth stops, the branch end is not recorded).

**Placement of blocks.** Wood: TreeBlockTypeLog.setBlock -> tree.setLogBlock(facing): the species' log (fireproof
gene picks the fireproof log) with the facing bits; a species with no wood type places vanilla wood with meta
+8 for N/S facing or +4 for E/W facing (TreeDefinition 1035). Leaves: tree.setLeaves -> TreeDefinition.setLeaves
(1066): place the leaves block (meta 0, flag 3), then set owner, decorative flag, and the Tree(genome) on the leaf
tile; if the leaf tile is missing or the block is not leaves, remove it. Vines: vanilla vine with meta N=1,
S=4, W=8, E=2, placed with NONE (only into air). Pods: tree.trySpawnFruitBlock(x,y,z) only when the target is
air or replaceable; it does nothing unless the fruit provider is suitable (Tree.java 228).

**Direction enum** (WorldGenArboriculture 286): order NORTH, SOUTH, WEST, EAST. getRandom = values()[rand(4)].
getRandomOther(dir) = the three others in enum order, pick index rand(3).

**Trunk: generateTreeTrunk(world, height, girth, yStart=0, vinesChance, leanDir, leanAmount).** Returns tops.
- leanStartY = floor(height * 0.33) (float times int, truncated).
- off = (girth-1)/2 (int division). prevX = prevZ = 0 (carried across all iterations; a quirk, keep it).
- Loops: x in [0,girth), z in [0,girth), y in [yStart, height), in that nesting order.
- lean(y) = 0 if y < leanStartY, else leanAmount * (y - leanStartY) / (height - leanStartY).
- xo = floor(leanDir.dx * lean - off), zo = floor(leanDir.dz * lean - off) (leanDir UNKNOWN has dx=dz=0).
- If (xo, zo) differs from the previous (prevX, prevZ): store it; if y > 0, place a wood step at (x+xo, y-1, z+zo)
  with facing leanDir, ALL; reset facing UP.
- Place wood at (x+xo, y, z+zo), ALL. addVines(x+xo, y, z+zo, vinesChance). If y+1 == height, add the top (x+xo, y, z+zo).
- After all loops: if spawnPods (the species allows fruit), generatePods(height, girth).
- Vines: when vinesChance <= 0, none. Otherwise each of W, E, N, S is tried with the chance, in that order.

**Pods: generatePods(height, girth).** For y in [3, height), x in [0,girth), z in [0,girth): only cells with x == 0 or
z == 0 (the x >= girth and z >= girth tests never fire). For each such cell try (x+1,y,z), (x-1,y,z), (x,y,z+1), (x,y,z-1),
offset by start, each through: if target is air or replaceable, tree.trySpawnFruitBlock.

**Support stems: generateSupportStems(height, girth, chance, maxH).** off = ceil(G/2.0); max = floor(G/2.0) + off;
if G even, max += 1. For x in [-off, max), z in [-off, max): skip the four corners (x==-off&&z==-off, x==max&&z==max,
x==-off&&z==max, x==max&&z==-off). For each other cell: stemHeight = rand(round(height * maxH)) (drawn BEFORE the
chance draw); if rf < chance, wood at (x, i, z) with SOFT for i in [0, stemHeight).

**Branches: generateBranches(startY, xo, zo, sY, sXZ, radius, count, chance=1.0).** radius < 1 -> 1. Returns ends.
For each direction in enum order N, S, W, E (wood facing = that direction): for i in [0,count): if !(rf > chance):
y=startY, x=xo, z=zo; for r in [0,radius): if rf < sY: y++ (wood facing is the previous one); else if rf < sXZ: a sideways
jitter: for N/S directions (dx==0) x += (rb ? +1 : -1), facing EAST; for E/W (dz==0) z += (rb ? +1 : -1), facing SOUTH;
else: x += dx, z += dz, facing = direction. Then addWood(x,y,z,SOFT); if it fails, break (end not recorded); else record end.

**Cylinders and spheres (WorldGenBase).**
- generateCylinder(centre, r, h, block, replace): cells x in [(int)(cx-r), (int)(cx-r)+(2r+1)), y in [cy, cy+h), z the same as x.
  A cell is placed when the 3D distance to (cx, y, cz) is <= r + 0.01. Facing is set per cell (EAST if x is the largest
  offset, SOUTH if z, else UP); only wood uses it.
- generateSphere(centre, int r, block, replace): cube of side 2r+1 starting at (cx-r, cy-r, cz-r); placed when the
  3D distance to the centre is <= r + 0.01.
- generateCircle(centre, r, w, h, block, chance, replace): the same square footprint over h layers; each cell draws
  rf first (skipped when rf > chance); placed when r - w - 0.01 < distance(xz) <= r + 0.01 (the ring of thickness w).
- generateAdjustedCylinder (WorldGenTree 39-52): centre = getCenteredAt(y, xo, zo); radius passed to generateCylinder
  is r + G. The 5-argument form uses SOFT; the 6-argument form uses the replace given; the 8-argument form has xo,zo.
- generateAdjustedCircle (WorldGenTree 54): centre = getCenteredAt; radius NOT adjusted.
- getCenteredAt(y, xo, zo): c = 0.5 when G even, else 0.0; centre = (c+xo, y, c+zo).

**Base generate (WorldGenTree.generate, used by Oak, DarkOak, Birch, AcaciaVanilla).** Trunk T(H, G), then
c H+1:0.0 N; c H:0.5 N; c H-1:1.9 N; c H-2:1.9 N. Pods via the trunk.

**Leaves are placed in the order each species writes them.** Every call above is in the order of the Java; see the
group headings. Branch ends often receive their own cylinder or ring after the branch call returns.

### Tree Shapes: columns

Oak, DarkOak, Birch, AcaciaVanilla, Poplar, Date, Larch, Balsa. Each row: height, trunk, leaf calls in order,
branches, extras. All radii adjusted (+G) as noted by `c`.

| Species | Height H | Trunk | Leaves, in order | Branches / vines / pods |
|---|---|---|---|---|
| Oak | 5+r(2) (vanilla base) | T(H,G) v=0 | c H+1:0.0 N; c H:0.5 N; c H-1:1.9 N; c H-2:1.9 N | none; P |
| DarkOak | 5+r(2) | as Oak (inherits WorldGenTree.generate) | as Oak | none; P |
| Birch | 5+r(2) | as Oak | as Oak | none; P |
| AcaciaVanilla | 5+r(2) | as Oak | as Oak | none; P |
| Poplar | 8+r(3) | T(H,G) v=0 | y = H+1 down to y = G (while y > G-1): c y:(G-1)/2 S | none; P |
| Date | 6+r(2) | T(H,G) v=0 | c H+1:2m S; c H:0.5m S; c H-1:0.0 S, with m = H/6.0 (float) | none; P |
| Larch | 6+r(5) | T(H,G) v=0 | c H+1:0.0 S; c H:sm S; then with y starting H-1 while y > 2: c y:2sm S, c y-1:sm S, repeat; sm = max(H/8 int, 1) | none; P |
| Balsa | 6+r(6) | T(H,G) v=0 | addLeaf(0,H,0) N (single block, no radius); c H-1:(G-1)/2 S; if H > 10: c H-2:(G-1)/2 S; then c y:(G-1)/2 S for y from (H-4 if H>10 else H-3) down to y = 7 | none; P |

Notes: Balsa's radius term (G-1)/2 is a float; Poplar's is too. Larch's `H/8` is integer division before max with 1.0.
Date's `2m`, `0.5m` use the float m.

### Tree Shapes: spheres

Lemon, Plum, Papaya, Ebony, Baobab, Greenheart (sipiri constant). Sphere crowns with a trunk, a sphere count
scaled by height, or a trunk that is replaced by many columns (Ebony).

| Species | Height H | Trunk | Leaves, in order | Branches / extras |
|---|---|---|---|---|
| Lemon | 6+r(3) | T(H,G) v=0 | yc = H-G if > 2 else 3; k(cen(yc,0,0); R) N with R = min(4, round((2+rand(G)) * H/4.0)) | P |
| Plum | 6+r(3) | as Lemon (identical code) | as Lemon | P |
| Papaya | 7+r(2) | T(H,G) v=0 | branches first: Br(H; 0.15, 0.25; R=H/4 (int); n1; p0.25), each end c end:1.0 N; then yc = H-G if > 3 else 4; k(cen(yc,0,0); round((2+rand(G)) * H/8.0)) N | P |
| Greenheart (Sipiri) | 10+r(8) | T(H,G) v=0.4; then S(0.5, 0.2) | c H+1:0.0 S; c H:0.5 S; c H-1:1.5 S; c H-2:1.9 S; c H-3:1.9 S; c H-4:1.5 S; c H-5:0.5 S. Then H/4 times: h = 10+rand(H-10) (if rb and h < H/2: h = H/2 + rand(H/2)); k((rand(3)-1, h, rand(3)-1); 1+rand(1)) N | P. H-10 must be > 0: H <= 10 throws in Java (see open) |
| Ebony | 10+r(4) | per cell (x,z) of the G square, x,z from -off with off=(G-1)/2: if rf < 0.6: wood ALL at (x,i,z) for i in [0,H), break when i > H/2 and rf < 0.1*(10/H) (int division); else clear (air) at (x,0,z). If no column was placed: T(H, G=1, v=0.6) fallback | 2H times: h = 2G+rand(H-G) (if rb and h < H/2: H/2+rand(H/2)); k((-G+rand(2G), h, -G+rand(2G)); 1+rand(G)) N | P only in the fallback trunk |
| Baobab | 6+r(6) | T(H-1, G) v=0; wood top: if rf < 0.3: cylinder (0,H-1,0) radius G, height 1, wood S; else if rb: radius G-1 S | branches first: Br(H; 0, 0.5; 4; n6), each end c end:0.0 N with h=2 (radius G); then c H+1:2.0 S; c H:1.5 S; c H-1:1.0 S; then H/2 times: h = H-1+rand(4) (if rb and h < H/2: H/2+rand(H/2)); k((-G+rand(2G), h, -G+rand(2G)); 1+(G>1 ? rand(G-1) : 0)) N; then H/4 times: delim = modifyByHeight(6,0,H); h = delim + (delim<H ? rand(H-delim) : 0); if rb and h < H/2: H/2+rand(H/2); k((-1+rand(3), h, -1+rand(3)); 1+rand(2)) N | P (trunk) |

Ebony's trunk cells are ALL (overwrite). The clear is air only. Ebony's H*2 sphere loop uses H-G; if G >= H the Java throws.

### Tree Shapes: branch_rings

Cherry, Spruce, Chestnut, Lime (SilverLime), Teak, Walnut, Wenge, Cocobolo. Branches end in ring or disc layers.

| Species | Height H | Trunk | Leaves, in order | Branches / extras |
|---|---|---|---|---|
| Cherry | 4+r(4) | T(H,G) v=0 | c H+1:0.0 S; c H:1.0 S; ls = H-1; for bw = H/2 (int), while ls > 2, bw++: lr = min(4, bw); Br(ls; 0.2, 0.5; R=bw; n1); each end: o(cen(end.y, x, z); lr; w3, h2; p1.0) N; ls -= 2 | P |
| Spruce | 5+r(3) | T(H,G) v=0 | c H+1:0.0 S; c H:1.0 S; bw = H/4; ls = H-1; while ls > 2: lr = min(4,bw); Br(ls; 0.2, 0.5; R=bw; n1); each end: o(cen; lr; w3, h2; p1.0) S; then c ls:2.0 S; ls--; c ls:1.0 S; ls--; bw++ | P (the ring is SOFT, Cherry's is NONE) |
| Chestnut | 7+r(3) | T(H,G) v=0 | c H+1:0.0 S; c H:0.5 S; ls = H-1; while ls > 4: c ls:2.0 S, ls--; if rb: c ls:2.0 S, ls--; Br(ls; 0.5, 0.5; R=H/2 (int); n2); each end c end:1.0 N h=2; then c ls:1.5 S | P |
| Lime (SilverLime) | 6+r(4) | T(H,G) v=0 | Br(3; 0.25, 0.1; R=round(H*0.25); n2; p0.5) first, each end c end:0.0 N h=1; then c H+1:0.0 S; then for y from H down to 2 with radius starting 1.0 and +0.25 per layer: c y:radius S | P |
| Teak | 6+r(3) | T(H,G) v=0 | lm = min(2, H/6.0); bw = H/3 (int); Br(H-3; 0.2, 0.5; R=bw; n1); each end o(cen(end.y, x, z); r=2.0 unadjusted; w=round(3*lm), h2; p1.0) N; then c H+1:0.0 S; c H:0.5*lm S; c H-1:1.9*lm S; c H-2:1.9*lm S; if rb: c H-3:1.9*lm S; then c ls:0.5*lm S with ls = H-3 (no rb) or H-4 (rb) | P |
| Walnut | 7+r(3) | T(H,G) v=0 | c H+1:0.0 S; c H:0.5 S; c H-1:1.5 S; c H-2:2.0 S; ls = H-3; bs = 2.0; while ls >= 3: lr = min(4, int bs); Br(ls; 0.2, 0.2; R=int bs; n1; p0.5); each end o(cen; lr; w2, h2; p1.0) S; ls--; bs += 0.25 | P |
| Wenge | 6+r(2) | T(H,G) v=0 | c H+1:0.0 S; c H:0.5 S; c H-1:1.5 S; c H-2:2.0 S; ls = H-3; bs = 3.0; while ls > 1: c ls:3.0 S; ls--; Br(ls; 0.2, 0.2; R=int bs; n2; p0.75); each end o(cen; 3.0 unadjusted; w3, h2; p1.0) S; ls--; bs += 0.5 | P |
| Cocobolo | 8+r(8) | T(H,G) v=0 | each top (x, H-1, z): addLeaf(x, H, z) N (single block); c H-1:1.0 S; if H > 10: c H-2:2.0 S, and the 0.0 layer is at H-3; else the 0.0 layer is at H-2. The 0.0 layer is c y:0.0 S (adjusted, h1). Then the diagonal loop: y starts at H-3 (H <= 10) or H-4 (H > 10) and runs down while y > 4: off = rb ? -1 : 1 (drawn each level); if y even: c(y; off,off; 2.0) N (8-arg, h1); else c(y; off,off; 0.0) N | P |

Cocobolo note: the layer walk is H-1 (r1.0) then (H>10: H-2 r2.0); then one 0.0 layer at H-2 (H<=10) or H-3 (H>10); the diagonal loop starts at the next level down and runs while y > 4. The row's loop start is H-3 (H<=10) or H-4 (H>10).

### Tree Shapes: supported

Kapok, Willow, Mahogany, Zebrawood, Sequoia, Giganteum, Jungle. Support stems and vines, with long branches.

| Species | Height H | Trunk | Leaves, in order | Branches / stems / extras |
|---|---|---|---|---|
| Kapok | 10+r(8) | T(H,G) v=0.6; S(0.8, 0.4) | c H+1:0.0 S; c H:0.5 S; c H-1:1.9 S; then one level at y = H-2: Br(H-2; 0.3, 0.25; R = round(G*2/1.5)+6; n6); each end c end.y+1:2.0 N h=2 | H/4 times: h=10+rand(max(1,H-10)) (if rb and h < H/2: H/2+rand(H/2)); k((-1+rand(3), h, -1+rand(3)); 1+rand(1)) N; P |
| Willow | 5+r(2) | T(H,G) v=0.8; S(0.2, 0.2) | c H+1:0.0 S; c H:1.5 S; c H-1:2.5 S; c H-2:3.0 S; c H-3:3.0 S; then for y from H-4 down to 3 (while y > 2): if (y-3) % 6 == 0: Br(y; 0,0; 2; n1) (ends discarded); then o((0,y,0); r4.0; w2, h1; p1.0) N (raw centre, unadjusted); after the loop: o((0,2,0); 4.0; w1,h1) N, o((0,1,0); 4.0; w1,h1) N, o((0,0,0); 4.0; w1,h1; p0.4) N | P |
| Mahogany | 12+r(6) | T(H,G) v=0.6; S(0.4, 0.4) | Br for y in {H-4, H-3}: Br(y; 0.15, 0.25; R=2; n1; p0.25), each end c end:2.0 N h=2; then c H+1:0.0 S; c H:1.5 S; c H-1:2.0 S; c H-2:3.0 S; c H-3:3.0 S; c H-4:2.0 S | P |
| Zebrawood | 8+r(8) | T(H,G) v=0; S(0.8, 0.3) | Br(H-4; 0.0, 0.25; R=3; n2; p0.75); each end c end:1.0 N h=2; then c H+1:0.0 S; c H:0.5 S; c H-1:1.9 S; c H-2:2.5 S; c H-3:2.5 S; c H-4:1.9 S; then H/4 times: h=10+rand(max(1,H-10)) (if rb and h<H/2: H/2+rand(H/2)); k((-1+rand(3), h, -1+rand(3)); 1) N | P |
| Sequoia | 20+r(5) | T(H,G) v=0; S(0.4, 0.4) | topHeight = H/3 + rand(H/6) (int divisions). For y in [topHeight, H): len = min(4, (H-y)/2 int); Br(y; 0.05, 0.25; len; n1; p0.5); each end c end:1.0 N h=1. Then c H+2:0.0 S; c H+1:1.0 S; c H:1.0 S; c y:1.0 S for y from H-1 down to topHeight+1; c topHeight:0.0 S | P |
| Giganteum | 35+r(15) | as Sequoia (inherits; ctor base 35 var 15) | as Sequoia | as Sequoia |
| Jungle | 5+r(2) (vanilla base) | if G >= 2: H = int(H*1.5), v=0.8; else v=0. T(H,G) with that v | if H > 10: for y = 6; y < H-2; y += rand(4): Br(y; 0.5, 0.0; 2; n1; p0.25); each end c end:0.0 N h=1. Then with m = H/7.0: c H+1:0.0 S; c H:0.5m S; c H-1:1.9m S; c H-2:1.9m S | P (trunk). H is not clamped after the x1.5 |

Mahogany branches are placed before the leaf layers. Kapok's branch radius uses G*2/1.5 with the level H-2 (only one level).
Sequoia branch lengths use int division: (H-y)/2 after Math.round on an int.

### Tree Shapes: branch_heavy

Maple, Pine, Ipe, Acacia, Padauk, Mahoe. Long branch sets, or a lean trunk with a second trunk.

| Species | Height H | Trunk | Leaves, in order | Branches / extras |
|---|---|---|---|---|
| Maple | 7+r(5) | T(H,G) v=0 | branches first: for y in [2, H-2): Br(y; 0.15, 0.25; R=round((H-y)*0.25); n1; p0.25), each end c end:2.0 N h=2; then dc = 1.0/H; c H+1:0.0 S; c H:1.0 S; while y > 1: c y:3*dc*k S; c y-1:2*dc*k S; k += 2 (k starts at 2) | P |
| Pine | 6+r(4) | T(H,G) v=0 | branches first: for y in [2, H-2): Br(y; 0.05, 0.1; R=round((H-y)*0.25); n1; p0.25), each end c end:2.0 N h=1; then dc = 1.25/H; c H+1:0.0 S; c H:1.0 S; while y > 1: c y:3*dc*k S; c y-1:2*dc*k S; k += 2 (k starts at 2) | P |
| Ipe | 6+r(4) | T(H,G) v=0 | ag = G*0.65 (float). c H+1:0.0 S; c H:0.2*ag S; c H-1:0.2*ag S; then for y = H-2 down by 2 while y > 2: radius = round(ag*(H-y)/1.5); Br(y; 0.25, 0.25; radius; n2) (ends collected); after the loop, each end c end:2.0 N h=2 | P |
| Acacia | 5+r(2) (base) | lean: d = random Direction; la = H/4.0; T(H,G) v=0 lean=d:la; if H > 5 and rb: d2 = random other than d; T(round(H*0.66), G) v=0 lean=d2:la; tops from both | for each top (x,y,z): yo = y+1; cm = (1.5H - yo + 2)/4.0; ct = max(1, round(yo/10.0)); c yo:cm N h=1; then yo -= 1; cw = rb ? 3.0 : 2.5; Br(yo-ct; 0, 0.1; R=round(cm*cw - 4.0); n2) (chance 1). Then each branch end (x,ye,z): ct2 = max(1, round(ye/10.0)); cm2 = (1.5H - ye + 2)/4.0; cw2 = rb ? 1.0 : 1.5; c (ye - ct2 + 1):(cm2*cw2) N h=ct2 | P (per trunk) |
| Padauk | 6+r(6) | T(H,G) v=0 | c H+1:0.0 S; c H:1.5 S; c H-1:3.0 S; then ct = rand(3)+1; ls = H-2; while ls > 3 and count < ct: c ls:4.5 S; ls--; count++; then for i in [0, 4G): if rb: side = ±1, len = nextInt(4), dir = N or E, all from new Random() (unseeded in Java); bs = ls (after decrement); for j in 1..len: if j == len and rb: bs++; wood ALL at (0,bs,j*side) for N or (j*side,bs,0) for E | P |
| Mahoe | 6+r(3) | T(H,G) v=0 | branches first: for y in [2, H-1): Br(y; 0.15, 0.25; R=round((H-y)*0.75); n1; p0.25), each end c end:2.0 N h=2; then yc = H-G if > 3 else 4; k(cen(yc,0,0); 3+rand(G)) N | P |

Padauk's side and direction draw from an unseeded Random; the port should use the world RNG (state in the outline,
the output is not reproducible in the original either).

### Tree Shapes: world generation

Not found in this decompile, for trees. Facts from the Java:
- `forustry.core.worldgen.WorldGenerator` generates apatite, copper and tin ore only (WorldGenerator 39-72). It has no tree decorator.
- `IWorldGenInterface.getTreeGenerators(String)` is declared in the API (forustry/api/world) and has no implementer in this source.
- Callers of `ITree.getTreeGenerator(world,x,y,z,bonemealed)`: TileSapling line 49 and 70 (sapling growth, passes `true` on one path
  and the bonemeal flag on the other), and the TreeGenHelper command (line 23, bonemealed = true). So trees are placed by saplings
  growing, not by biome chance.
- Tree.getTreeGenerator (124) = genome primary species -> getGenerator().getWorldGenerator(tree). The species generator is the class above.
- Growth gate: GrowthProvider.canGrow (see base). The sapling tick chance and TileSapling flow are in the tree_growth slice; not read here.

So the "decorator" is the sapling tick plus canGrow. No biome list or chance is in this part.

### Tree Shapes: placement notes for builders

- Leaves always go through TreeDefinition.setLeaves (tile owner and genome); a builder must keep the owner on every leaf.
- Replace modes decide where the tree may overwrite. Trunk and Ebony columns are ALL; most canopy is N or S (see the rows).
- Every `c` in a row adds G to the radius. Writing the radius without G is the most likely mistake.
- Calls with `ring` or `sphere` (`k`) do not add G. Calls marked `cen()` use the half-girth centre for even G.
