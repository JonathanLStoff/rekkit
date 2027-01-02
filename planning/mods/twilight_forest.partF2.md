# Twilight Forust: part F2 (world generators: tree helpers and the remaining trees)

Source: `assets/decompiled/TwilightForest/twilightforest/world/` (class prefix `TF`). Behaviour written in our own words. Obfuscated names are not reproduced. Blocks are named plainly: "log", "leaves", "root", "hedge", "firefly", "cicada", "magic log", "magic leaves", "magic core log", "mushroom block". Anything not confirmed in the source is marked **unverified**.

Companion to `twilight_forust.partF.md` (sections 1 to 2d there). Status: all eleven classes in the slice are written. Some block ids are unverified (see section 4).

## 1. Generator helpers (TFGenerator, lines 329 to 373)

Both helpers look at the block cell's neighbours and return a boolean.

- `hasAirAround(world, x, y, z)`: true if ANY of these five neighbours is air (id 0): +x, -x, +z, -z, and the cell directly above. The cell below is not checked. Used for the "trunk or root" choice at a base and for root growth.
- `isNearSolid(world, x, y, z)`: true if ANY of the four horizontal neighbours (+x, -x, +z, -z) has a solid material. The cell above and below are not checked. Used by the root line rule.

Port: two pure neighbour tests. Needs code (no data form).

## 2. Trees (continued)

### 2e. Hollow tree (TFGenHollowTree)

Parameters: trunk = log meta 0, branch meta 12, leaves meta 0, root meta 0. The class also has a no-argument and a boolean constructor. The fields are protected so the subclasses below can change them.

Main entry:
1. Height = 32 + random(0..63), so 32 to 95. Diameter ("d") = 1 + random(0..3), so 1 to 4.
2. Bounds: origin y >= 1 and origin y + height + d <= world max height (TFWorld.MAXHEIGHT).
3. Crown clearance: crown radius R = 4*d + 8. Every cell in the box x,z within ±R and y from (height - R) to (height + R) above the origin must be air or the unverified block "N" (probably leaves, **unverified**). Any other block fails the whole tree.
4. Ground: the block under the origin must be grass or dirt (the same ground pair as the oak in 2a).
5. Trunk (see 2e-trunk below).
6. Fireflies: count = random(0..3d-1) + 5, then one extra (the loop runs count+1 times). Each: height = int(height * rand * 0.9) + height/10 (so about the lower 10% of the tree is skipped), side = a random angle, placed by the firefly placement rule (2e-creatures).
7. Cicadas: a second group, same count formula and same height rule, placed with the cicada placement rule.
8. Full crown (2e-crown, four rings).
9. Small branches: count = random(0..2) + 3 (3 to 5) then one extra (loop runs count+1 times, so 4 to 6). Each at height int(height * rand * 0.9) + height/10, angle = random, length 4.0, tilt 0.35, leafy = true (small branch with a leaf blob).
10. Two root rings (2e-rings, size = root), both at the base with shallow tilt. Returns true.

Shared geometry used everywhere in this class:
- Disc distance for an offset (ax, az) with ax, az >= 0: int(max(ax, az) + min(ax, az) * 0.5). This is the same formula as the disc helper in part F, section 1.
- Ring of branches (`buildBranchRing`): count = random(max - min) + min, then the loop runs count+1 times (so a ring has min+1 to max branches, max inclusive). Angle step = 1/(count+1), plus one shared random offset in [0,1). Each branch's height = branchHeight, or branchHeight - heightVar + random(0..2*heightVar-1) when heightVar > 0. Branch kind by `size`: 2 = large branch, 1 = medium branch, 3 = root line, anything else = small branch.
- Branch start point: a point at radius d from the trunk axis at the given angle, at the branch height, tilt 0.5 (horizontal). Each branch line starts there and goes out `length` along the given angle and tilt.

#### 2e-trunk

- Below the origin (4 layers, dy = -4 to -1): for each (dx, dz) in the square ±d, if the disc distance is <= d, the cell becomes trunk if `hasAirAround` else root. (Below-ground trunk is the root flare.)
- Above the origin (dy = 0 to height): for each (dx, dz) in the square ±d, the shell is the cells with disc distance in (hollow, d], where hollow = int(d/2). Shell cells become trunk (trunk meta 0, overwrite).
- Core: cells where disc distance == hollow AND dx == hollow get the unverified block "N2" (hollow-core marker, **unverified** id) with meta 8. For d = 1 this is the centre column only. So the trunk is hollow inside, with a marker column in the middle.

#### 2e-crown (buildFullCrown, R = 4*d + 4, bvar = d + 2)

Four ring calls, in this order:
1. Height = height - R, heightVar 0, length R, tilt 0.35, min bvar, max bvar+2, size large, leafy = true.
2. Height = height - R/2, length R, tilt 0.28, min bvar, max bvar+2, size medium, leafy = true.
3. Height = height, length R, tilt 0.15, min 2, max 4, size large, leafy = true.
4. Height = height, length R/2 (int), tilt 0.05, min bvar, max bvar+2, size medium, leafy = true.

#### 2e-rings (after small branches)

- Ring A: height 3, heightVar 2, length 6, tilt 0.75, min 3, max 5, size root, leafy false.
- Ring B: height 1, heightVar 2, length 8, tilt 0.9, min 3, max 5, size root, leafy false.

#### 2e-branch shapes

- Large branch: line of log (branch meta) from the start point, length L. Then `reinforcements` = random(0..2) extra parallel lines (each offset by one cell: up or down, and +x or +z), each from its own offset start point to the same end point. Leaf blob radius 3 at the end (one cell higher). Then medium branches: count = random(0 .. int(L/6) - 1) + random(0..1) + 1 (loop runs count+1 times). Each at fraction 0.3 to 0.6 out along the parent, angle offset up to ±0.225 alternating sign by index, length 0.6*L, same tilt. Then small branches: count = random(0..1) + 1 (loop runs count+1 times). Each at fraction 0.25 to 0.5 out, angle offset up to ±0.25 alternating, length max(0.3*L, 2.0).
- Medium branch: log line of length L; if leafy, leaf blob radius 2 at the end. Then shoots: count = random(0..1) + 1 (loop runs count+1 times). Shoot i has angle offset (step*i - 0.4) with step = 0.8/count, a fraction 0.2 to 1.0 out along the parent, tilt scaled by a random 0.15 to 0.9, and length 0.4*L, leafy same as parent (small branch).
- Small branch: log line of length L. If leafy, leaf blob radius random(1..2) at the end.
- Root line (`makeRoot`): start point at radius d, at the branch height, tilt 0.5. Walk the line from the start to the end. While still above ground: a cell with air around it (hasAirAround) becomes branch log (branch meta) and the cell below it too. The first cell with no air around, and every later cell, becomes root (root meta 0), and so does the cell below it. Stop-above-ground is a one-way latch.

#### 2e-creatures

- Firefly (`addFirefly`): point at radius d+1 from the trunk, at the given height, angle random, tilt 0.5. The angle (mod 1) picks the metadata: (0.875..1] or [0..0.125] = 3, (0.125..0.375] = 1, (0.375..0.625] = 4, (0.625..0.875] = 2. Placed only if the firefly block says it can stay there, and only into air (no overwrite).
- Cicada: same point and metadata rule, but the default meta is 1 and the block is cicada. Placed the same way (can stay, air only).

Needs code: yes (disc, ring and branch walks, root latch, creature placement).

### 2f. Huge canopy tree (TFGenHugeCanopyTree)

Parameters: trunk = log meta 1, branch meta 13, leaves meta 1, root meta 0. The class has no constructor arguments.

1. Height = 35. With chance 1/3 add random(0..9). With a further 1/8 chance (only inside the first) add random(0..9) again. So 35 to 54.
2. Ground under origin: grass or dirt. Origin y < world max height - height.
3. Trunk (2f-trunk).
4. Branches: count = 5 + random(0..2) (5 to 7). A shared random offset. Branch b: height = height - 23 + int(b*1.5); branch length 17, angle 0.3*b + offset, tilt 0.25 (45 degrees up from vertical, so rising about as far as it goes out).
5. Roots: count = 4 + random(0..2) (4 to 6). A shared random offset. Root b: starts at (origin x, origin y - b - 2, origin z), length 8, angle 0.278*b + offset, tilt 0.8 (steeply down). Returns true.

#### 2f-trunk

- Flare: for dy = -6 to -1, the four cells of a 2x2 square at the origin (x, x+1, z, z+1) become branch log (meta 13) if `hasAirAround`, else root. (Note: flare uses branch meta 13, not the trunk meta 1. Oddity, see below.)
- Trunk: four parallel vertical lines (2x2 square) from the origin to the top point, length = height, each log meta 1 (overwrite).
- Top: the four-way crown cluster (2f-cluster) at the top point.

#### 2f-cluster (`makeLeafNode`, used at the trunk top and at each branch end)

Centre at point P = (px, py, pz):
- Four straight arms of log meta 13, length 4: +x, -x, +z, -z from P.
- Eight single log cells (meta 13): (+5, 0, +1), (+5, 0, -1), (-5, 0, +1), (-5, 0, -1), (+1, 0, +5), (-1, 0, +5), (+1, 0, -5), (-1, 0, -5).
- Four diagonal lines of log meta 13: (+1,0,0) to (+4,0,+3); (-1,0,0) to (-4,0,-3); (0,0,+1) to (-3,0,+4); (0,0,-1) to (+3,0,-4).
- Leaf discs (leaves meta 1, air only, not overwriting): radius 4 at P.y - 2; radius 7 at P.y - 1; radius 8 at P.y; radius 6 at P.y + 1; radius 3 at P.y + 2. Discs use the part F disc formula (octagon-ish).

#### 2f-branch

- Line of log (meta 13) from the branch start (origin x, height above origin) to the branch end, length 17, angle as in 4 above, tilt 0.25. A second line one block lower (same x, z end) is drawn in the same way, so each branch is two logs thick.
- The 2f-cluster at the branch end.

Creatures: none (the trunk-firefly argument is passed but never used).
Chests and spawners: none.

Needs code: yes (2x2 trunk, root flare choice, four-way cluster, branch pair).
Plain data feature possible? No: the cluster is a fixed shape, but the trunk-to-branch geometry, the random count and height rules, and the root latch need code.

### 2g. Small rainboak (TFGenSmallRainboak)

Subclass of the small twilight oak (2a in partF.md). Only change: leaf meta = 3 (instead of 0). Everything else (height, clearance, canopy, trunk) comes from 2a with the default minimum height of 4.

Needs code: no new code. A data-only tree could match it if the leaf meta is 3 and the rest of 2a is ported.

### 2h. Large rainboak (TFGenLargeRainboak)

Parameters (defaults): trunk log, leaves meta 3, branch axis by meta, height attenuation 0.618, branch slope 0.381, scale width 1.0, leaf density 1.0, trunk size 1, height limit limit 12, leaf distance limit 4. The generator keeps its own random source, seeded from the caller's random each call.

Main entry (in order):
1. Seed private random from caller random.
2. If the stored height limit is 0 (first call on this instance), set it to 5 + random(0..heightLimitLimit - 1), so 5 to 16. The value is then kept for later calls (see Oddities).
3. Valid location (validTreeLocation): the block under the origin must be grass or dirt. Then check a vertical line from the origin up to origin + height limit - 1. If the line is clear, OK. If it hits something after k steps (k < 6), fail. If it hits after k >= 6 steps, the height limit is cut to k and the tree is still placed.
4. Leaf node list (2h-nodes).
5. Leaves (2h-leaves).
6. Trunk (2h-trunk).
7. Branch bases (2h-bases).
Returns true.

#### 2h-envelope

- `layerSize(t)` for height t above the origin: if t < 0.3 * limit, the value is negative (no leaves at that height). Else with half = limit/2 and d = half - t: d = 0 gives half; |d| >= half gives 0; else sqrt(half^2 - d^2). Return that value times 0.5. So the crown is a half-ellipse envelope between 0.3 limit and the top, peak width about a quarter of the limit.
- `leafSize(k)` for offset k from the node's bottom (0 to leafDistanceLimit - 1): end layers (k = 0 and last) = radius 2.0; middle layers = radius 3.0; out of range = -1 (no leaves). With the wider setting (leaf distance limit 5), the layers are 2, 3, 3, 3, 2.

#### 2h-nodes (generateLeafNodeList)

- Trunk top-of-attach height = int(limit * 0.618), but at most limit - 1.
- Node count per level: var1 = int(1.382 + (density * limit / 13)^2), at least 1.
- First node: the origin's column at top level = origin y + limit - leafDistanceLimit, with its attach height = origin y + trunk attach height.
- Then walk levels from that top level down to the origin level. For each level with envelope >= 0, try var1 times: pick a radius = scale * envelope * (rand float + 0.328), a random angle in full turn; the node cell = origin x/z plus radius times sin/cos, rounded (+0.5). Accept the node only if the vertical segment of length leafDistanceLimit above it is clear (no obstacle). Its attach height = the node height minus horizontal distance from the origin times 0.381 (branch slope), but capped at the attach height; accept only if the line from the attach point to the node is clear. Record node (x, level y, z, attach height).
- Levels below 0.3 limit are skipped by the envelope.

#### 2h-leaves

For each node: for each of the leafDistanceLimit layers, from the node's y upward: radius = leafSize(offset), then a horizontal disc of leaves (meta 3) at that layer. Disc cells: offset (dx, dz) with |dx|, |dz| <= int(radius + 0.618), and (|dx| + 0.5)^2 + (|dz| + 0.5)^2 <= radius^2. A leaf is placed only if the cell is air or can be replaced by leaves.

#### 2h-trunk

Vertical line of log meta 0 from the origin to the origin + height (height = the attach height of the top, from 2h-nodes step 1). If trunk size is 2 (not the default), three more parallel lines are drawn (+x, +x and +z, +z).

#### 2h-bases

For each node: if (attach height above origin) >= 0.2 * limit, draw a log line from the node's attach point (origin x/z at the attach height) to the node cell. Nodes lower than 0.2 limit get no branch.

#### 2h-line rule (`placeBlockLine`, used by trunk and branches)

Walk from A to B along the longest axis (ties keep the lower axis index). Each step rounds the other two axes. Log meta: 0 for a cell whose offset from A is purely vertical, 4 if the x-offset is the largest horizontal offset, 8 if the z-offset is the largest horizontal offset (so the log's axis matches its direction). Writes include both ends.

Creatures: none. Chests: none.

Needs code: yes (envelope, node walk, line axis meta). Data feature: no (node placement is random and depends on the existing blocks).

### 2i. Meadow tree (TFGenMeadowTree)

Subclass of the hollow tree. Its `a` method returns false at once (height 30 and diameter 7 are set but never used). So it places nothing. The class is disabled in the source.

Needs code: none (nothing to port except a note that the tree is off).

### 2j. Miners tree (TFGenMinersTree)

Parameters: trunk = magic log meta 2, branch meta = 2 | 12 = 14, leaves = magic leaves meta 2, root meta 0. Not a hollow tree; a subclass of the base generator.

1. Ground: the block under the origin must be grass or dirt (by material), and origin y < world max height - 12.
2. Trunk: 10 blocks of magic log, meta 14 (branch meta, not 2), from origin y to origin y + 9 (overwrite).
3. Five branch cells on each of two sides of the trunk top (z + side):
   - (z + 1) at height +9, bushy leaves.
   - (z + 2) at height +9, plain leaves.
   - (z + 3) at height +8, plain leaves.
   - (z + 4) at height +7, plain leaves.
   - (z + 5) at height +6, plain leaves.
   The same five on the -z side (z - 1 ... z - 5). Each branch cell is one magic log block, meta 14 (overwrite). Its leaves are then placed (air only):
   - Bushy: the full 3x3x3 cube around the branch cell (27 cells).
   - Plain: the cube cells where the y offset is 0 or the x offset is 0 (15 cells).
4. Core: magic core log at origin y + 1, meta 14 (overwrites the trunk cell there).
5. Base: if the cell below the origin has air around (hasAirAround), it becomes magic log meta 2; otherwise root.
6. Roots: count = 3 + random(0..1). A shared random offset. Root b: starts at (origin x, origin y - b - 2, origin z), length 6, angle 0.3*b + offset, tilt 0.8. Same root rule as the huge canopy (see 2f, and the root line rule below). Returns true.

Root line rule (`drawRoot`, the same in several trees): if the endpoint is solid, draw the whole line as root (overwrite). Otherwise walk the line and make a cell root only if it is non-air or `isNearSolid` (see section 1).

Creatures: none. Chests: none.

Needs code: yes (cube leaf pattern, root rule). Data feature: the trunk and fixed cubes could be a template; roots and the random branch rules need code.

### 2k. Sorting tree (TFGenSortingTree)

Parameters: trunk = magic log meta 3 (used for trunk, core and base), branch meta = 15 (not used by this tree), leaves = magic leaves meta 3, root meta 0.

1. Ground: grass or dirt under origin (by material), and origin y < world max height - 12.
2. Trunk: 4 blocks of magic log, meta 3, from origin y to origin y + 3 (overwrite).
3. Leaves: two plain leaf cubes, centred at origin y + 2 and origin y + 3. Plain cube = cells of the 3x3x3 with (y offset 0) or (|x| + |z| <= 1). That is 9 cells at the middle layer and 5 cells in each of the layers above and below (19 cells per cube). Leaves are placed air only.
4. Core: magic core log at origin y + 1, meta 3 (overwrite).
5. Returns true. No roots, no base change, no creatures.

Creatures: none. Chests: none.

Needs code: no real logic beyond the cube pattern. Data feature: possible, as a fixed template with the core block.

### 2l. Tree of time (TFGenTreeOfTime)

Subclass of the hollow tree (2e). Constructor sets: trunk = magic log meta 0, branch meta 12, leaves = magic leaves meta 0.

1. Height = 8 (fixed), diameter = 1 (fixed).
2. Bounds: origin y >= 1 and origin y + 8 + 1 <= world max height.
3. Ground: grass or dirt under origin (by block id). No crown clearance test (unlike 2e).
4. Trunk: the hollow-tree trunk rule with d = 1 (see 2e-trunk). Result: a 3x3 square of magic log (meta 0) from the flare to the top, with the centre column replaced by the unverified hollow-core block "N2" (meta 8). Below-ground flare: cells become trunk or root by the air-around rule.
5. Tiny crown (four rings):
   - Height 4, heightVar 0, length 4, tilt 0.35, min 1, max 3, size medium, leafy.
   - Height 6, heightVar 0, length 4, tilt 0.28, min 1, max 3, size medium, leafy.
   - Height 8, heightVar 0, length 4, tilt 0.15, min 2, max 4, size small, leafy.
   - Height 8, heightVar 0, length 2, tilt 0.05, min 1, max 3, size small, leafy.
   Leaf blobs use magic leaves meta 0.
6. Root rings (size root):
   - Height 1, heightVar 0, length 12, tilt 0.75, min 3, max 5, leafy false.
   - Height 1, heightVar 2, length 18, tilt 0.9, min 3, max 5, leafy false.
7. Core: the single cell at (origin x - 1, origin y + 2, origin z) becomes magic core log, meta 0 (overwrite).
8. Returns true.

Creatures: none. Fireflies: none (the firefly call is not made here). Chests: none.

Needs code: yes (ring and root walks). Data feature: no.

### 2m. Tree of transformation (TFGenTreeOfTransformation)

Subclass of the canopy tree (2b in partF.md). Constructor sets: trunk = magic log meta 1, branch meta 13, leaves = magic leaves meta 1, minimum height 11, and both extra-height chances set to the largest int. So the 2b random extra height practically never fires and the tree is 11 tall (1/2^31 chance for each extra step).

Everything else (ground check, trunk line, crown discs, branch count and angles, root count and angles, firefly on the trunk) is the canopy algorithm of 2b. Note the firefly still follows 2b: inherited code, not checked here.

Needs code: no new code beyond 2b.

### 2n. Canopy mushroom (TFGenCanopyMushroom)

Parameters: stem meta 10, branch meta 15, cap meta 5 base, block id chosen per tree (see step 2).

1. Height = 12, plus (1/3 chance) random(0..4), plus (further 1/8 chance) random(0..4). So 12 to 20.
2. Ground under origin: grass, dirt, or a third ground block (id unverified, call it "mycelium"). Origin y < 256 - height - 1.
3. Wood choice: with chance 1/3 the mushroom block is one variant, else the other (brown or red mushroom block). The same block is used for stems and caps.
4. Trunk: vertical line from the origin to origin + height - 1 (stem meta 10). Then the cap disc at the top (height). A firefly is placed at a random height 3 to 9 (random 3 + random(0..6)) on a random side of the trunk (see 2n-firefly).
5. Branches: count = 3 + random(0..1). A shared random offset. Branch b: start height = height - 5 + b, length 9, angle 0.3*b + offset, tilt 0.2 (nearly horizontal with a slight rise). Each branch end point D is found with the part F point rule.
   - Horizontal part: a line at the start height from the origin to D's x and z, branch meta 15.
   - Stem part: a vertical line from one block above the start height to one netherracklow D.y, stem meta 10, at D's x and z.
   - Cap: disc at D (see 2n-cap).
6. Returns true.

#### 2n-cap (`drawMushroomCircle`, radius 4)

For each (dx, dz) with 0 <= dx, dz <= 4, the disc distance is int(max + min * 0.5) with the special case (3,3) = 6. Cells are placed (overwrite) at the cap's y:
- Axis cells (dx = 0): interior (dz < 4) = meta 5 on both z sides; rim (dz = 4) = meta 8 on +z, meta 2 on -z.
- Axis cells (dz = 0): interior (dx < 4) = meta 5 on both x sides; rim (dx = 4) = meta 6 on +x, meta 4 on -x.
- Off-axis, distance < 4: meta 5 in all four quadrants.
- Off-axis, distance == 4: rim, meta 9 in (+x,+z), 3 in (+x,-z), 7 in (-x,+z), 1 in (-x,-z).
- Anything farther is not placed.
This is a one-layer disc of cap blocks, not a volume. The meta codes are the standard mushroom-block cap-edge codes (5 = inside, 1 to 9 = rim directions, 10 = stem) and are read from the source (confirmed as numbers; the block ids are **unverified**).

#### 2n-firefly

From the trunk origin, height h (3 to 9) above origin, side chosen by int(angle * 4) = 0: +x, 1: -x, 2: +z, 3: -z. The firefly block (meta 0) is placed only into air.

Creatures: fireflies only (one per tree, from the trunk).
Chests: none.

Needs code: yes (cap metadata pattern, branch stems). Data feature: the cap is a fixed template per ground type; the random branch count and the stem-plus-horizontal branch pair need code.

## 3. Oddities and bugs (with port recommendation)

1. Large rainboak caches its height limit on the generator instance (`if heightLimit == 0` only the first call sets it). If one instance is reused, every tree after the first has the same height. Port: draw the height from the random source on every call.
2. Huge canopy trunk flare uses branch meta 13 for the flare cells, not the trunk meta 1. Unclear if intended. Port: keep the branch meta (matches the source) and note it.
3. Meadow tree is disabled (returns false). Port: do not register it, or keep it off.
4. Hollow tree and tree of time use the unverified hollow-core block (id "N2", meta 8). Its real name is unverified; confirm before porting.
5. Hollow tree's crown clearance treats leaves as free space. Confirm the block name before porting.
6. Canopy mushroom uses brown and red mushroom blocks and mycelium as ground. Confirm the names.
7. Tree of transformation sets the extra-height chance to the largest int; the tree is effectively always 11 tall. Port: a fixed height of 11 (no random growth).
8. The large rainboak's one-cell placement helper (the six-argument placement in its tree layer and line code) is unverified: the source may overwrite or only fill air. Port: fill air only for leaves (the source checks for it explicitly); check the log case in the source before porting.

## 4. Status

- Read: TFGenerator 329-373 (helpers); TFGenHollowTree (all); TFGenHugeCanopyTree (all); TFGenSmallRainboak; TFGenLargeRainboak (all); TFGenMeadowTree; TFGenMinersTree; TFGenSortingTree; TFGenTreeOfTime; TFGenTreeOfTransformation; TFGenCanopyMushroom.
- Resolved from the source fields: N = leaves, N2 = vine, ground C = mycelium, the two mushroom blocks = brown and red. Unverified: the placement overwrite rule of the large rainboak six-argument helper.
