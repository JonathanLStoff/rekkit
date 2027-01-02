# Twilight Forust: part F (world generators: shared helpers, trees, small features)

Source: `assets/decompiled/TwilightForest/twilightforest/world/` (class prefix `TF`). Behaviour written in our own words. Obfuscated names are not reproduced; block references are given as plain names ("log", "leaves", "root", "hedge", "firefly").

Status of this file: written in parts. Groups done so far: 1 (generator helpers, partly), 2 (trees: small oak, canopy, mangrove, dark canopy). Remaining groups are marked "not yet read" at the end.

## 1. Generator base (TFGenerator)

Every feature is a `TFGenerator` with one entry point: given world, random, and an origin (x, y, z), it returns true if it placed something and false otherwise. Trees and features do all their own ground checks.

Placement primitive, `putBlockAndMetadata`:
- `priority = true`: overwrite whatever is there.
- `priority = false`: write only if the target cell is air (id 0); otherwise do nothing and report false.
- Block and metadata are written as-is. No neighbour updates are asked for beyond what the engine does by default.

`translate(x, y, z, distance, angle, tilt)` finds a point from an origin:
- `angle` is a fraction of a full turn (0..1 maps to 0..2*pi).
- `tilt` is a fraction of pi measured from straight up (0 = straight up, 1 = straight down, 0.5 = horizontal).
- Result: dx = round(sin(angle) * sin(tilt) * distance), dy = round(cos(tilt) * distance), dz = round(cos(angle) * sin(tilt) * distance). The result is truncated to int. Port this as a plain function (pure data math, no engine need).

Line drawing: `getBresehnamArray(a, b)` returns every integer cell on a 3D line from a to b, including both ends, using the standard "step along the longest axis, carry error on the other two" walk. `drawBresehnam` writes those cells with the given block and metadata. Port: any integer 3D line algorithm that includes both endpoints and steps one cell per longest-axis unit is equivalent. Pure code; no data form.

Circle: `drawCircle(centre, rad, block, meta, priority)` fills a flat disc in the horizontal plane (same y). For each offset (dx, dz) with 0 <= dx, dz <= rad, the distance is max(dx, dz) + min(dx, dz) * 0.5 (integer truncation), with a special case: (3,3) counts as distance 6. A cell is drawn when distance <= rad, mirrored into all four quadrants. So the disc is an octagon-ish shape, not a true circle. Port this exact formula. `drawDiameterCircle` takes a diameter: odd diameter = one circle of radius (d-1)/2; even diameter = that same circle drawn at four offsets (+0/+1 in x and z), so the disc is shifted half a block.

Blob: `drawBlob(centre, rad, ...)` fills a 3D ball-like shape. For each (dx, dy, dz) in the positive octant, the distance is the largest axis offset plus half the second-largest plus a quarter of the smallest (truncated). Cells with distance <= rad are mirrored to all eight octants. Port this formula.

Helpers:
- `isAreaClear`: true only if every column under the footprint has a ground block of grass, dirt, or the "twilight" dirt type, and every cell in the box above is free (the engine's "can place" test). Used by bigger features.
- `fill(origin, w, h, d, block, meta)`: solid box fill, no checks.
- `randStone(rand, n)`: returns the plain stone block most of the time, and the other stone variant with chance 1/n.
- `hasAirAround`, `isNearSolid`: root helpers. Their bodies are at lines 329 onward of TFGenerator. Not yet read: their exact neighbour rules are unverified.

Needs code: yes for line, circle and blob helpers (they are pure integer math over placed blocks). In modern Minecraft they would still need code, since they draw blocks one by one in a loop. Data-only feature JSON cannot express the octagon formula or the random-walk root placement.

## 2. Trees

### 2a. Small twilight oak (TFGenSmallTwilightOak)

Parameters: trunk block = log meta 0, branch meta = 12 (the trunk meta OR 12), leaf block = leaves meta 0, root block = root meta 0. Minimum height is a constructor argument (default 4 when built with the one-arg constructor; the two-arg form lets the caller set it).

Algorithm:
1. Height = minHeight + random(0..2). So the trunk is minHeight to minHeight+2 blocks high, excluding the top leaf part.
2. Clearance check from the base (y) up to y + height + 1. At each level the required clear radius is 0 at the base level, 1 in the middle, 2 in the top two levels. Every cell in that square must be air, leaves, a wood block, or the two "ground-ish" ids (the Twilight grass/dirt pair used for the oak). Any other solid block, or any cell outside the world height range (0..255), fails the whole tree.
3. Base check: the block under the trunk must be one of the two ground ids (the same pair as in step 2) and the build must stay below height 256 - height - 1.
4. Ground under the trunk becomes the dirt-type block (the second ground id). Nothing else changes there.
5. Leaf canopy: starts at z-level (y - 3 + height) up to (y + height), a stack of square layers. Half-width at each layer = 3 + 0 minus (layer offset from top / 2), so the top layer is narrow and the layers widen going down. Corner cells of each square (where both |dx| and |dz| are at the full half-width) are kept with chance 1/2 only, and the top-most layer always keeps all cells that are not corners. A leaf is placed only where the existing block is air or can be replaced by leaves.
6. Trunk: from y up to y + height - 1, a column of trunk block (meta 0). Only cells that are air or leaves are overwritten. Returns true.

Creatures, chests, fireflies: none placed by this generator.

Needs code: yes (height random, corner chance, clearance test). A data-only feature could cover the trunk and a fixed leaf blob, but not the corner-chance rule or the clearance test. Port as code.

### 2b. Canopy tree (TFGenCanopyTree)

Parameters: trunk = log meta 1, branch meta = 13, leaves meta 1, root block meta 0. Minimum height 20.

Algorithm:
1. Ground check: block under the origin must be a grass or dirt-type block, and origin y < world max height - 12.
2. Height = 20. With chance 1/3 add random(0..4); and with a further 1/8 chance add another random(0..4). Height is therefore 20 to 28.
3. Main trunk: a straight line from (x, y, z) up to (x, y + height, z) using the line draw (see section 1). Each trunk cell is log meta 1. Along the way, a firefly is placed on a random side of the trunk at a random height 3 to 9 above a point (see "creatures" below). Note: firefly placement uses the trunk's own base and a random height 3..9 offset.
4. Crown: the trunk line ends at the top point (y + height). There the 4 side cells (+x, -x, +z, -z) become branch-meta log, then three flat leaf discs are drawn (leaves meta 1) at top height -1 (radius 3), at top height (radius 4), and at top height +1 (radius 2).
5. Branches: 3 or 4 branches (3 + random(0..1)). The first is the trunk (see 3). The others are sideways lines of length 9 starting at height (height - 10 + index), with a horizontal angle of 0.3 * index + a shared random offset in [0,1), and a tilt of 0.2 (near horizontal, slightly up). Each branch's endpoint gets the same 4 branch-log cells and 3 leaf discs as in 4.
6. Base: if air is around the block under the origin (rule in section 1, unverified details), the block under the trunk is trunk log meta 0; otherwise it is root meta 0.
7. Roots: 3 or 4 (3 + random(0..1)). Each root starts at (x, y - b - 2, z) for root index b, and runs a line of length 6 at horizontal angle 0.3 * b + shared offset and tilt 0.8 (sloped down). If the endpoint is solid, the whole line is root. Otherwise each cell is root only if the cell is non-air or next to solid.
8. Returns true.

Creatures: fireflies (block "firefly") are placed as a side effect along the trunk; at most one per trunk branch point, placed beside the trunk at one of four sides chosen by a random angle.

Needs code: yes. The branch-endpoint leaf stack, the random tilts, and the root "only where next to solid" rule are code, not data.

### 2c. Mangrove tree (TFGenMangroveTree)

Parameters: trunk = log meta 2, branch meta 14, leaves meta 2, root meta 0.

Algorithm:
1. Ground: block under origin must be the mangrove-ground id (a specific ground block in the source, unverified which name), and origin y < 109.
2. Trunk: a line from (x, y + 5, z) up to a point 6 to 8 blocks out, at horizontal angle 0 and tilt 0 (straight up). Actually the first call draws from height 5 with length 6..8, angle 0, tilt 0: the trunk is a straight column of trunk log meta 2. At its endpoint, a small leaf cluster forms (see step 5).
3. Side branches: count = random(0..2). Each branch starts at height 7 + index, has length 6 or 7 (6 + random(0..1)), horizontal angle 0.3 * index + shared offset, tilt 0.25 (close to vertical). Each branch line is branch-meta log (14).
4. Leaf cluster at each branch endpoint: a random size bSize = 2, 3, or 4 (2 + random(0..2)). If bSize > 2, the four side cells of the endpoint get branch log. Then three discs of leaves meta 2: radius bSize - 1 at height -1, radius bSize at height 0, radius bSize - 2 at height +1 (radius is clamped to a nonnegative value by the disc formula; a radius of 0 or less draws the centre only or nothing, unverified).
5. Roots: count = 3 + random(0..1). Each root starts at height 5 above origin, runs a line of length 12 with tilt 0.75 to 0.85 (random) and horizontal angle 0.4 * index + shared offset. The root walks the line; while the cell has air around it (rule unverified) and it is still above ground, each cell becomes branch log (meta 14) and the cell one below too. The first cell that does not have air around it, and every cell after it, becomes root (meta 0) on the cell and the cell below. Once the root hits ground it stops being branch log.
6. Firefly: one firefly at a random height 5 to 9 above origin, at a random side of the trunk.
7. Returns true.

Creatures: one firefly.

Needs code: yes. The root "stop at first solid" and the leaf clusters with random sizes need code.

### 2d. Dark canopy tree (TFGenDarkCanopyTree)

Parameters: trunk = log meta 3, branch meta 15, leaves = hedge block meta 1 (a hedge, not leaves), root meta 0.

Algorithm:
1. Ground search: starting at the origin height and going down to sea level, look for the first block that is a grass or dirt-type block (solid, not a stone/leaf). Stop without success if a liquid or a "blocking" material is met first. If found, the origin is moved to the air cell just above it. If not found, the tree fails.
2. Clearance: the origin's four side neighbours (+x, -x, +z, -z) at the same height must not be the "fluid-free" material type used for hedge (the source checks the material type is not the one that marks foliage). If any neighbour is that type, fail.
3. Height = 4 + random(0..2). Trunk is a straight line from origin to origin + height (log meta 3).
4. Four branches. Each has horizontal angle 0.23 * index + shared offset (offset is a random float 0..1), tilt 0.23, length 8, starting at height (height - 4 + index / 2) (integer division). Branch line is branch-meta log (15).
5. Branch leaves: at the endpoint, if any of: the cell below, the cell above, or the cell 4 blocks away on any of the four horizontal sides is air, then draw four hedge discs. Leaf size = 4, with chance 1/3 of being 3, 4 or 5 (4 + random(-1..1)). Discs: radius size at height -1, radius size + 1 at height 0, radius size at height +1, radius size - 2 at height +2. Hedge meta 1.
6. Light: a helper exists that clears sky light in a disc under a branch, but the main path does not call it (unverified; it is defined in the source).
7. Base: if air around the trunk base, the cell under origin becomes trunk log meta 3; otherwise root meta 0.
8. Roots: count = 3 + random(0..1). Each root starts at height (y - b - 2), runs a line of length 5, angle 0.3 * b + shared offset, tilt 0.8. Same rule as oak: if the endpoint is solid, draw a full line of root; otherwise only cells that are non-air or next to solid.
9. Returns true.

Creatures: none.

Needs code: yes. Ground search, the hedge leaves, and the sky-light helper need code.

## Remaining work (not yet read)

- Generator helpers: `hasAirAround`, `isNearSolid` (TFGenerator lines 329 to end). Unverified: exact neighbour rules used by the root and base checks in 2b, 2c, 2d.
- Trees still to read: GenHollowTree, GenHugeCanopyTree, GenLargeRainboak, GenSmallRainboak, GenMeadowTree, GenMinersTree, GenSortingTree, GenTreeOfTime, GenTreeOfTransformation, GenCanopyMushroom.
- Small features still to read: GenCaveStalactite, GenOutsideStalagmite, GenFireJet, GenFoundation, GenHangBerries, GenMonolith, GenMyceliumBlob, GenPenguins, GenPlantRoots, GenWoodRoots, GenStoneCircle, GenWell, GenWitchHut, MapGenHollowTree.
- Chest loot tables and spawner creatures: not read.
- Plain-data vs code verdicts for the rest: not yet decided.
