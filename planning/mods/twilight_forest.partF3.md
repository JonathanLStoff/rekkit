# Twilight Forust: part F3 (world generators: small features, batch of fourteen)

Source: `assets/decompiled/TwilightForest/twilightforest/world/` (class prefix `TF`). Behaviour written in our own words. Block identities are given as plain names only where the outline makes them certain; every other block reference is "block X (identity unverified)", because the outline shows only obfuscated field ids. Shared helpers (`putBlock`, `isAreaClear`, `randStone`, `drawCircle`, `drawBlob`, `translate`) are as defined in `twilight_forust.partF.md` section 1.

Status: classes done 14 of 14 (sections 1 to 14). Class name map: "MapGenHollowTree" in the brief is the file TFGenHollowTree.java (section 14). Outside stalagmite is a subclass of the stalactite (section 2). Whole-class reads were done for all fourteen; the only parts not read are the bodies of helper methods these classes call (`canPlaceRootBelow`, `isAreaClear`, `hasAirAround`, `drawBlob`, `drawBresehnam`, `translate`, the basement treasure table in TFTreasure, and the entity classes), which are covered by part F section 1 or marked unverified.

Data-form note: none of these classes is a plain data feature in modern Minecraft as written. Each one needs code, because each draws blocks in loops with random rules, a ground scan, or an attempt loop.

## 1. GenCaveStalactite (spikes hanging from a ceiling, or rising from a floor)

Class: a generator with a fixed block type, a size factor (a fraction, 0 to 1), and a hang flag. `dir` is -1 when hanging, +1 when upright.

Choosing a block (`makeRandomOreStalactite(rand, hillSize)`, used by ore-hill decoration; all results hang):
- Tier 3, when hillSize >= 3, or hillSize >= 2 with chance 1/5. Roll s3 in 0..12:
  - 0 or 1: diamond ore, size = rand * 0.5.
  - 2 or 3: lapis ore, size = rand * 0.8.
  - 4: emerald ore, size = rand * 0.5.
  - 5..12: nothing from this tier, falls through.
- Tier 2, when hillSize >= 2, or hillSize >= 1 with chance 1/5. Roll s2 in 0..5:
  - 0: gold ore, size = rand * 0.6.
  - 1 or 2: redstone ore, size = rand * 0.8.
  - 3..5: falls through.
- Tier 1 (always). Roll s1 in 0..4:
  - 0 or 1: iron ore, size = rand * 0.7.
  - 2 or 3: coal ore, size = rand * 0.8.
  - 4: glowstone, size = rand * 0.5.
- Order of rand draws: the tier-3 roll (and its size draw) first, then tier 2, then tier 1.

`generate(world, rand, x, y, z)` (returns true only when the spike is made):
1. Scan up from y to world height. The first non-air cell must be one of the stone-like blocks c or e (unverified: class not in the name table). Its y is `ceiling`. If a different block is hit first, return false. If no non-air cell is found, return false.
2. Scan down from y while the scan y is above 4. The first non-air cell is `floor` if it is one of: unverified blocks c, e, h, i (class not in the name table). For hanging spikes, any non-air cell is accepted as floor (the hang branch skips the check). If no non-air is found, floor stays -1.
3. `length = int((ceiling - floor) * size)`. Caps: diamond ore at most 4; emerald ore at most 3; gold ore at most 6; and when length > 8 and the block is Q, aQ, K or bg, length = 8.
4. For glowstone, the column at (x, z) gets one extra column-level update call (the outline calls a method on the chunk; its effect is unverified, probably a height or light refresh).
5. Call `makeSpike(world, rand, x, hang ? ceiling : floor, z, length)`.

`makeSpike(world, rand, x, y, z, maxLength)`:
- diameter = int(maxLength / 4.5). Loop dx and dz from -diameter to +diameter (a square).
- dist = int(max(|dx|, |dz|) + min(|dx|, |dz|) * 0.5). The same octagon-style distance as the disc helper.
- If dist == 0, spike length = maxLength. Otherwise spike length = rand in [0, int(maxLength / (dist + 0.25))). At the lengths used (4 to 8) the upper bound is never zero.
- If the cell one step opposite the spike direction (y - dir) is not a full solid cube, spike length = 0.
- For dy stepping by dir from 0 until spike length * dir: place the spike block with the non-priority put (only into air). Cells already filled stay as they are.
- Returns true.

Chest: none. Spawner: none. Ground and room: needs a non-air ceiling or floor cell in a column; no height range is set in the class (the caller sets it).
Needs code: yes. The per-cell random length and the dist formula cannot be a data feature.

## 2. GenOutsideStalagmite (a single upright spike on open ground)

Subclass of GenCaveStalactite. Fixed block type "block w" (identity unverified; it is the usual ground-spike block in the source, not confirmed). Size 1.0, upright (dir +1).

`generate`:
1. length = rand in [5, 14] (rand(10) + 5).
2. If `isAreaClear(world, rand, x, y, z, 1, length, 1)` is false, return false.
3. Otherwise `makeSpike(world, rand, x, y - 1, z, length)`. Note the base is at y - 1; the spike's first placed cell is y - 1, and the ground check is at y - 2.

The clear-area check means: a 1 by 1 footprint, `length` tall, with grass, dirt or twilight dirt under it and free air above (see partF helper notes).

Chest: none. Spawner: none. Height: no explicit range in the class.
Needs code: yes (same spike routine plus a clear-area test).

## 3. GenFireJet (a plant on a flat ground patch, with a fire-base under it)

Constructor: plant block id and metadata, set by the caller.

`generate(world, rand, x, y, z)`: four attempts, each:
1. Pick a point near the origin: dx = x + rand(8) - rand(8), dy = y + rand(4) - rand(4), dz = z + rand(8) - rand(8). Draw order is x, then y, then z, each as two draws. The offsets are in -7..7 (x and z) and -3..3 (y), with a triangle-like spread toward the centre.
2. Accept the point only if all of these hold:
   - the cell at (dx, dy, dz) passes the first world test (the outline names it as the "can place" test, so it is air or replaceable);
   - a second world test passes on the same cell (method unnamed in the outline; probably exposure to sky; unverified);
   - the five ground cells are all the same ground block b (unverified: class not in the name table) at (dx, dy-1, dz), (dx+1, dy-1, dz), (dx-1, dy-1, dz), (dx, dy-1, dz+1), (dx, dy-1, dz-1). Diagonals are not checked.
3. When accepted:
   - Set (dx, dy-1, dz) to the plant block with its metadata. The ground block at the centre is replaced by the plant.
   - For rx in -2..2 and rz in -2..2 (a 5 by 5 square at y = dy-2):
     - If the offset is in the inner 3 by 3 (rx and rz both in -1..1): set flowing lava at (dx+rx, dy-2, dz+rz), unconditionally.
     - Otherwise (outer ring): set stone at that cell, unless the cell already holds unverified block i (skipped).
   - For every cell of the 5 by 5 square at y = dy-3: set stone, unconditionally.
4. The method returns true after the four attempts, even if none was accepted.

Chest: none. Spawner: none. Height: relative to the origin only; no range given.
Needs code: yes (rolls, the five-cell test, and layered fills).
Unverified: the identity of blocks F, w, b, and what the second world test checks.

## 4. GenFoundation (a stone-pillar platform, sometimes with a basement vault)

`generate(world, rand, x, y, z)`:
1. sx = rand in [5, 9] (5 + rand(5)); sz = rand in [5, 9].
2. If `isAreaClear(world, rand, x, y, z, sx, 4, sz)` is false, return false. The clear box is sx wide, 4 tall, sz deep.
3. For cx in 0..sx and cz in 0..sz (inclusive, so (sx+1) by (sz+1) cells):
   - Edge cell (cx or cz is 0 or the far edge): draw ht = rand in [1, 4] (rand(4) + 1). Then for cy in 0..ht, put `randStone(rand, cy + 1)` at (x+cx, y+cy-1, z+cz), priority on. So each edge column is ht + 1 blocks tall, starting one netherracklow the origin. Stone variant: plain stone normally, the other variant with chance 1/(cy+1); the bottom block (cy = 0) is therefore always the other variant, as the helper defines it.
   - Interior cell: with chance 2/3 (rand(3) != 0), put planks at (x+cx, y-1, z+cz), priority on. With chance 1/3 nothing is placed.
4. With chance 1/2 (rand(2) == 0), a basement:
   - Clear the interior (cx in 1..sx-1, cz in 1..sz-1) at y-3 and y-4 to air, priority on.
   - Pick cx = rand in [1, sx-1] and cz = rand in [1, sz-1]. Call the "basement" treasure generator (from TFTreasure, not read) at (x+cx, y-4, z+cz). Its table and chest contents are unverified here.
5. Returns true.

Chest: one, inside the basement, from the basement treasure table (table contents: unverified, it lives in TFTreasure). Spawner: none.
Ground and room: a flat, clear box of about 5 to 9 by 5 to 9 by 4 above the origin.
Needs code: yes (the edge-pillar and interior random rules, plus the call to the treasure generator).

## 5. GenHangBerries (plant roots hanging down from a branch, on a random walk)

Uses the plant block (TFBlocks.plant) with metadata 13, and the root-below test `canPlaceRootBelow` from BlockTFPlant (the test's body is in another class, not read; unverified).

`generate(world, rand, x, y, z)`:
1. Set copyX = x and copyZ = z.
2. While y > 5:
   - If the cell (x, y, z) is replaceable (air) AND `canPlaceRootBelow(world, x, y+1, z)` is true AND rand(6) > 0 (a chance of 5/6): set (x, y, z) to plant with metadata 13, and stop.
   - Otherwise move: x = copyX + rand(4) - rand(4), z = copyZ + rand(4) - rand(4) (a random step of -3..3 around the original column, drawn fresh each time, not a step from the last position), and y = y - 1.
3. Returns true, even if nothing was placed.

Chest: none. Spawner: none. Height: walks down from the origin, stops at y 5 or above.
Needs code: yes (a downward search with a random sideways drift).
Unverified: the exact body of `canPlaceRootBelow`.

## 6. GenMonolith (a four-corner stone pillar, with two ravens)

Ravens: entity class EntityTFRaven (behaviour not read here).

`generate(world, rand, x, y, z)`:
1. ht = rand in [10, 19] (rand(10) + 10). dir = rand in [0, 3].
2. If `isAreaClear(world, rand, x, y, z, 2, ht, 2)` is false, return false (a 2 by ht by 2 footprint).
3. Corner heights (h0 at (0,0), h1 at (1,0), h2 at (0,1), h3 at (1,1)), each as a fraction of ht (int truncated):
   - dir 0: h0 = ht, h1 = 0.75 ht, h2 = 0.75 ht, h3 = 0.5 ht.
   - dir 1: h0 = 0.5 ht, h1 = ht, h2 = 0.75 ht, h3 = 0.75 ht.
   - dir 2: h0 = 0.75 ht, h1 = 0.5 ht, h2 = ht, h3 = 0.75 ht.
   - dir 3 (and any other value): h0 = 0.75 ht, h1 = 0.75 ht, h2 = 0.5 ht, h3 = ht.
   So the tall corner is ht and the others are shorter, turned by dir.
4. Each corner column: cy from 0 to h (inclusive) at height y + cy - 1, priority on. The top cell (cy == ht) is lapis block; every other cell is obsidian (identities unverified). Only the tall corner reaches cy == ht, so only it gets the cap block.
5. Two ravens: for i in 0..1, dx = x + rand(8) - rand(8), dz = z + rand(8) - rand(8), dy = the top solid height at (dx, dz). Spawn one raven at (dx, dy, dz) with yaw = rand * 360, pitch 0. Added to the world directly (not a spawner).
6. Returns true.

Chest: none. Spawner: none (two raven entities spawned once, not repeated).
Needs code: yes (corner table per direction, the cap rule, entity spawns on the surface).

## 7. GenMyceliumBlob (a round patch of mycelium on dirt and grass)

Extends the vanilla world-generator base class, not TFGenerator. So it writes straight to the world: no priority flag and no putBlock.

Constructor: one int, the size bound `numberOfBlocks`. The mycelium block is fixed (mycelium).

`generate(world, rand, x, y, z)`:
1. l (radius) = rand in [2, numberOfBlocks - 1] (rand(numberOfBlocks - 2) + 2).
2. For every column in the square of side 2l around (x, z): if (dx*dx + dz*dz) <= l*l (a true circle, not the octagon used elsewhere), then for each y in (y-1, y, y+1):
   - read the block; if it is dirt or grass (both unverified; the two ground types the blob may replace), set it to mycelium.
3. Returns true.

Chest: none. Spawner: none.
Needs code: yes (circle loop over a 3-high band, replacing only two block types).

## 8. GenPenguins (ten penguin spawns on the surface)

Entity class EntityTFPenguin (behaviour not read here).

`generate(world, rand, x, y, z)`:
1. Ten times: dx = x + rand(8) - rand(8), dz = z + rand(8) - rand(8). dy = the top solid height at (dx, dz). Spawn one penguin at (dx, dy, dz) with yaw = rand * 360, pitch 0.
2. No check on the spot: each attempt spawns, even on water or a wall (the outline has no test).
3. Returns true.

Chest: none. Spawner: none. Count: always 10 penguins per call, within about 7 blocks of the origin.
Needs code: yes (entity spawns at a surface height). Could be a data-driven spawn in modern Minecraft only if the spread and count are accepted as-is, but the lack of a surface check would be lost.

## 9. GenPlantRoots (a vertical run of plant roots, drifting down a shaft)

Same root test as GenHangBerries (`canPlaceRootBelow` from BlockTFPlant, body not read). Plant block with metadata 14.

`generate(world, rand, x, y, z)`:
1. copyX = x, copyZ = z.
2. While y > 5, for each level:
   - If (x, y, z) is replaceable AND `canPlaceRootBelow(world, x, y+1, z)` AND rand(6) > 0 (chance 5/6): place plant with metadata 14 at (x, y, z). The column does not move.
   - Otherwise: x = copyX + rand(4) - rand(4), z = copyZ + rand(4) - rand(4). The sideways drift happens only on a failed level.
   - Either way, y = y - 1.
3. Does not stop after a placement, so it may place a run of roots down the shaft. Returns true.

Chest: none. Spawner: none.
Needs code: yes.
Difference from GenHangBerries: HangBerries places one root, then stops, and always drifts. PlantRoots places many, and drifts only on a miss.

## 10. GenWoodRoots (a branching root system from a ground block)

Root block: the root block with metadata 0. Ore block: the root block with metadata 1 (used for the ball of nodes below).

`generate(world, rand, x, y, z)`:
1. The origin cell must be stone exactly, else return false.
2. length = rand * 6 + rand * 6 + 4 (range 4 to 16, a sum of two uniform draws, so peaked near 10). If length > y, length = y.
3. tilt = 0.6 + rand * 0.3 (0.6 to 0.9 of pi from straight up, so mostly sideways and downward). angle = rand (0 to 1).
4. Return drawRoot(origin, length, angle, tilt).

`drawRoot(world, rand, x, y, z, length, angle, tilt)`:
1. dest = translate(origin, length, angle, tilt). If the cell at dest is not stone, return false.
2. Draw a straight integer line from origin to dest with the root block (metadata 0), priority on.
3. If length > 8 and rand(3) > 0 (chance 2/3): a branch.
   - nextSrc = translate(origin, length / 2, angle, tilt): the branch starts halfway along this root.
   - nextAngle = (angle + 0.25 + rand * 0.5) mod 1; nextTilt = 0.6 + rand * 0.3; recurse with length / 2.
4. If length > 6 and rand(4) == 0 (chance 1/4): a node cluster.
   - ballSrc = translate(origin, length / 2, angle, tilt).
   - ballDest = translate(ballSrc, 1.5, (angle + 0.5) mod 1, 0.75). Both int-truncated.
   - Set the eight corners of the box spanned by ballSrc and ballDest to the ore block (root, metadata 1), overwriting whatever is there (no air check).
5. Returns true (the outer call returns true even if a branch failed).

Chest: none. Spawner: none. Height: length is capped at the origin height.
Needs code: yes (trig placement, recursion, a random tree shape).

## 11. GenStoneCircle (a ring of eight short pillars on an open clearing)

Placement uses no random numbers; it is fully deterministic.

`generate(world, rand, x, y, z)`:
1. Check a 7 by 7 square centred on (x, z), for all cx and cz in -3..3:
   - The block at (x+cx, y-1, z+cz) must be a full solid cube (the outline's "is solid" test).
   - Each of the five cells at y + 0..4 above it must pass the free-cell test (air or replaceable).
   - If any check fails, return false.
2. Eight pillars, each 3 blocks tall (cy 0..2, so y to y+2), mossy cobblestone (identity unverified), priority on. Positions relative to (x, z):
   - (-3, 0), (+3, 0), (0, -3), (0, +3): the four cardinal points, radius 3.
   - (-2, -2), (+2, -2), (-2, +2), (+2, +2): the four corners, offset 2.
   The centre and the rest of the 7 by 7 square are left empty.
3. Returns true. Chest: none. Spawner: none.

Needs code: yes as written. Possible alternative in modern Minecraft: a fixed template of eight pillars, plus a placement rule that requires solid ground and a clear 7 by 7 by 5 box. The template route is unverified (not checked against the engine).

## 12. GenWell (a stone well head, with a shaft down into the ground)

`generate(world, rand, x, y, z)`: with chance 1/4 (rand(4) == 0) build the 4 by 4 well, else the 3 by 3 well. One draw decides.

### 3 by 3 well (`generate3x3Well`)
1. isAreaClear with footprint 3, height 4, depth 3. Fail: return false.
2. Ground ring at y (mossy cobblestone, priority on): the eight edge cells of the 3 by 3 square. Centre (1,1) at y: water (identity unverified).
3. Corner posts at y+1 and y+2: the four corners (fence).
4. Roof ring at y+3: the eight edge cells, wooden slab with metadata 0. Centre (1,1) at y+3: planks.
5. Shaft under the centre (1,1), walking dy = -1, -2, ... down to -20:
   - Stop if the block at the cell is not one of the four ground types (dirt, grass, gravel, stone), or if the cell below is not a solid cube.
   - Otherwise place water at (x+1, y+dy, z+1), priority on.
   - Treasure check, once per well (a flag): if dy < -15 (so dy is -16 to -20), not yet done, and rand(8) == 0 (chance 1/8 at each such level): place water at (x+2, y+dy, z+1); clear to air the two cells (x+3, y+dy+1, z+1) and (x+3, y+dy, z+1); call the basement treasure generator at (x+3, y+dy, z+1); set the flag.
   - The shaft check can end the loop early. Then no treasure is made, unless it was made already.
6. Returns true.

Chest: at most one, from the basement treasure table (in TFTreasure, not read), in a side alcove at depth 16 to 20. Overall chance is not 1/8: it is 1 - (7/8)^k where k is the number of levels in 16..20 the shaft reaches.
Spawner: none.

### 4 by 4 well (`generate4x4Well`)
1. isAreaClear with footprint 4, height 4, depth 4. Fail: return false.
2. Ground ring at y (mossy cobblestone): the 12 edge cells of the 4 by 4 square. Inner 2 by 2 at y: water, four cells.
3. Corner posts at y+1 and y+2: the four corners (fence).
4. Roof ring at y+3: the 12 edge cells, wooden slab metadata 0. Inner 2 by 2 at y+3: planks.
5. Four shafts, one per inner column (dx and dz each 1 or 2). For each column, dy from -1 down to -20:
   - Stop on a non-ground block, or a non-solid cell below (same rule as the 3 by 3 well).
   - Otherwise place water.
6. No treasure in the 4 by 4 well. Returns true.

Chest: none. Spawner: none.
Needs code: yes (choice roll, ground-walking shafts, a once-per-well treasure roll).

## 13. GenWitchHut (a small wooden-and-stone hut with a Skeleton Druid spawner)

Footprint 5 wide, 7 tall, 6 deep. Note: the outline gives the hut's footprint as x 0..6, z 0..6 (the wall posts at x = 6 are outside the 5-wide check, so the check is the footprint of the base, and the posts overhang by one). Checked with isAreaClear(5, 7, 6).

`generate(world, rand, x, y, z)`: returns the result of `generateTinyHut`.

`generateTinyHut` builds, in this order (all priority on):
1. Floor and base, y: stone variants via randStone (n = 1, so the alternate variant every time, per the helper rule) at the listed cells, bricks at the door-side and back-side cells. Block au placed at (x+1, y, z+3). Block be placed at (x+1, y-1, z+3) (below the floor; identity unverified).
2. Walls, y+1 and y+2: randStone with n = 2 (y+1) and n = 3 (y+2), bricks at the left wall cells (x 0..1, z 2..4). Corners and walls alternate.
3. Upper walls and gable at y+2 to y+3: randStone with n = 3 (y+2), n = 4 (y+3 ring along z = 1 and z = 5, x 2..4).
4. Roof: bricks at a central spine (x 0, z 2..4 at y+3; x 0, z 3 at y+4, y+5, y+6 up to the ridge). Randstone n = 5 at (3, y+4, 1) and (3, y+4, 5). Note one cell (x+5, y+2, z+4) uses n = 1, which is probably a typo in the source; it is kept as written.
5. Roof planks and stairs: a large set of blocks double slab (am) and slab (an), both with metadata 2, placed in rings at y+2 (along x 0 and x 6, and z 0 and z 6), y+3 (x 1 and x 5 rows), y+4 (x 1..2 and 4..5 ring), y+5, y+6, and y+7 at the two gable ends (x 3, z 0 and z 6, block an). Identities of am and an are unverified; they are most likely a slab or stair pair, used for a pitched roof. Metadata 2 is the same for every cell.
6. Spawner: spawner is placed at (x+3, y+1, z+3) with the engine's set-block call (no priority). Then its tile entity is set to spawn "Skeleton Druid" (through the TFCreatures helper, name lookup by string). This is the only mob source.
7. Returns true.

Chest: none in this class (no treasure call). Spawner: one, at (x+3, y+1, z+3), mob "Skeleton Druid".
Needs code: yes (the hand-placed layout is data-like, but the spawner name is set in code. As a template it could be data; the spawner setup would need a tile-entity or spawner-data hook.)
Unverified: identities of blocks ao, am, an, au, be, av, E, bc, bR, A, ar; whether the roof-ring rows are complete (they are as listed).

## 14. GenHollowTree (the hollow trunk tree; the outline's "MapGenHollowTree" is this class, TFGenHollowTree)

Class: extends TFGenerator; constructor takes a boolean (passed to the base). Fields: trunk block (TFBlocks.log, meta 0), branch meta 12 on the trunk block, leaf block (TFBlocks.leaves, meta 0), root block (TFBlocks.root, meta 0). Two static counters (trees made, total time) are statistics only.

Shorthand used below: `h` = height, `d` = diameter, `cr` = crown radius.

`generate(world, rand, x, y, z)`:
1. height = rand in [32, 95] (rand(64) + 32). diameter = rand in [1, 4] (rand(4) + 1).
2. Reject if y < 1 or y + height + diameter > the world maximum height.
3. cr = d*4 + 8. Clearance box: dx and dz in -cr..cr, dy in (h - cr)..(h + cr) relative to y. Every cell must be air or leaves (identity unverified; the outline allows it, probably a leaf-like filler). Any other block: return false.
4. The ground under the origin (y-1) must be grass or dirt. Else return false.
5. buildTrunk(d, h).
6. Fireflies: n = rand(3d) + 5 draws, but the loop runs `i <= n`, so n + 1 attempts. Each: fHeight = int(h * rand * 0.9) + h/10; angle = rand; addFirefly at translate(origin raised by fHeight, radius d+1, angle, tilt 0.5). Metadata by the angle's quarter: wrapped angle in (0.875..1 or 0..0.125] gives 3; (0.125..0.375] gives 1; (0.375..0.625] gives 4; (0.625..0.875] gives 2. Placed only if the firefly block accepts the spot; non-priority.
7. Cicadas: the same loop, count rand(3d) + 5 again (again n + 1 attempts), addCicada: same placement, same quarter map except default meta 1, block cicada.
8. buildFullCrown(d, h).
9. Branches: n = rand(3) + 3 (3 to 5), loop `i <= n` (so 4 to 6 branches). Each: branchHeight = int(h * rand * 0.9) + h/10; rotation = rand; makeSmallBranch(trunk origin, branchHeight, length 4.0, tilt 0.35, leafy true).
10. Two root rings: buildBranchRing(d, branchHeight 3, heightVar 2, length 6, lengthVar 0, tilt 0.75, tiltVar 0, min 3, max 5, size 3 = roots, leafy false), then buildBranchRing(d, 1, 2, 8, 0, 0.9, 0.0, 3, 5, 3, false).
11. Return true (the static counters are updated).

`buildFullCrown(d, h)`: cr2 = d*4 + 4, bvar = d + 2. Four rings (all leafy):
- height h - cr2, heightVar 0, length cr2, tilt 0.35, count bvar..bvar+2, size 2 (large branches).
- height h - cr2/2, length cr2, tilt 0.28, count bvar..bvar+2, size 1 (medium).
- height h, length cr2, tilt 0.15, count 2..4, size 2 (large).
- height h, length cr2/2, tilt 0.05, count bvar..bvar+2, size 1 (medium).

`buildWeakCrown(d, h)`: same shape with a fixed cr of 8 and bvar 2, counts of 1 per ring. Not called from generate() in this class; caller unknown (unverified).

`buildBranchRing(...)`: n = rand in [min, max) + min; step = 1/(n+1); offset = rand. Loop `i <= n` (n + 1 branches). Height: if heightVar > 0, branchHeight - heightVar + rand(2*heightVar); else branchHeight. Angle for branch i = i*step + offset. Size selects the builder: 2 large, 1 medium, 3 root, anything else small.

`buildTrunk(d, h)`:
1. Root pass: for dx, dz in -d..d and dy in -4..-1 (below the origin): if the cell's distance (the octagon metric, int(max + min*0.5)) is <= d: if the cell has air around it, set the trunk block (meta 0), else set the root block (meta 0). Plain set, no priority.
2. Trunk pass: for dx, dz in -d..d and dy in 0..h: if dist in (d/2, d], place the trunk block meta 0 with priority. If dist <= d/2, nothing (the core is not carved, it keeps whatever was there). If dist == d/2 and dx == d/2, place vine with meta 8 (identity unverified, a hollow-edge marker) with priority.
So the trunk is a log cylinder of radius d with a hollow core of radius d/2, and a column of bx on one side of the core.

`makeSmallBranch(src, length, angle, tilt, leafy)`: dest = translate(src, length, angle, tilt); draw a straight line of the trunk block with branch meta 12, priority; if leafy: leaf radius rand(2)+1 (1 or 2) as a leaf blob at dest, non-priority.

`makeMedBranch(src, length, angle, tilt, leafy)`: dest = translate(src, length, angle, tilt); draw the branch line (meta 12, priority); if leafy: leaf blob radius 2 at dest. shoots = rand(2) + 1; step = 0.8/shoots. For i in 0..shoots: angleVar = step*i - 0.4; outVar = rand*0.8 + 0.2; tiltVar = rand*0.75 + 0.15; start = translate(src, length*outVar, angle, tilt); makeSmallBranch(start, length*0.4, angle + angleVar, tilt*tiltVar, leafy).

`makeLargeBranch(src, length, angle, tilt, leafy)`: draw the branch line (meta 12, priority). reinforcements = rand(3); for i in 0..reinforcements draw a parallel line of the same trunk block from src offset by (1,1,0), (1,-1,0), (0,1,1) in turn, to the same dest. If leafy: leaf blob radius 3 at (dest.x, dest.y+1, dest.z). Medium count = rand(int(length/6)) + rand(2) + 1, each: outVar = rand*0.3 + 0.3; angleVar = rand*0.225 with alternating sign; start = translate(src, length*outVar, angle, tilt); makeMedBranch(start, length*0.6, angle+angleVar, tilt, leafy). Small count = rand(2) + 1, each: outVar = rand*0.25 + 0.25; angleVar = rand*0.25 with alternating sign; makeSmallBranch(start, max(length*0.3, 2.0), angle+angleVar, tilt, leafy).

`makeRoot(d, bh, length, angle, tilt)`: src = translate(origin raised by bh, d, angle, 0.5); dest = translate(src, length, angle, tilt); walk the integer line src to dest. While still above ground, each cell with air around it gets the trunk block (meta 12) at the cell and one below. The first cell with no air around turns the walk into roots: that cell and every later cell get the root block (meta 0) at the cell and one below, plain set. Once a root, always a root.

Chest: none. Spawners: none. Fireflies and cicadas are block placements (TFBlocks.firefly, TFBlocks.cicada), not spawns.
Needs code: yes (recursive branch tree with random angles, crown rings, octagon-metric trunk).
Height: origin y >= 1; total height up to about 95 + 4 plus the crown radius, must fit the world limit.

## Oddities and bugs (this batch so far)

- Monolith ravens and Penguins spawn at the surface height with no check that the spot is dry, solid, or free of another entity. Port: keep as written, or add a check, and record it.
- Mycelium blob extends the vanilla base, so it has no priority flag. Port as a direct block write only where the block is one of the two ground types.
- PlantRoots, HangBerries, FireJet, WoodRoots: each returns true even when nothing was placed.
- HollowTree loops `i <= n` for fireflies, cicadas, branches and rings, so each count is one more than the random draw says (n + 1 items). Port the real count (n + 1), or the tree will look different from the original.
- HollowTree and Monolith: the code calls nextInt(0) if the length is under 6 (int(length/6) = 0). The generate() path never reaches that case (crown lengths are at least 8), so it is safe there, but a port must keep the lengths at 6 or more or guard the call.
- WoodRoots: the root cell must be stone exactly; a root that lands on any other block is dropped (the whole recursive branch is skipped), so the root count varies a lot by terrain.
- WitchHut: one wall cell (x+5, y+2, z+4) uses stone variant n = 1 while its neighbours use n = 3; likely a source typo. Kept as written, flagged.
- WitchHut places the spawner with the plain set call before getting its tile entity; a port must set the spawner's mob type after the block exists.
- StoneCircle uses no randomness at all; the only check is solid ground under a 7 by 7 square and five free cells above it.
- Unverified after this pass: only the floor and ground blocks c, e, h, i and b (class not in the name table). Everything else resolved from the source fields.

- FireJet and HangBerries return true when nothing was placed. A caller that counts placements will count failures. Port: return "placed" honestly, or keep the caller's expectation in mind.
- Stalactite `makeRandomOreStalactite`: the tier-3 and tier-2 branches fall through on rolls the branch does not cover, so an unusual hill size gives a block from a lower tier. Port the same fall-through, it is the intended distribution.
- Stalactite glowstone triggers a column refresh inside generation. Port it as a call to the engine's light or height refresh, not as data.
- Foundation's randStone with n = 1 always gives the alternate stone variant for the bottom block of each edge column. Port as written.
- Unverified: the floor and ground blocks c, e, h, i and b only.

## 15. Small-feature rates and worker notes (tf-features-4)

Random feature pick (the biome decorator's single roll): one gate roll per chunk at 1 in 6, then one of six features chosen uniformly. Each feature therefore lands at 1 in 36 per chunk. The six: stone circle, well, witch hut, outside stalagmite, foundation, monolith.

| feature | weight | chance per chunk | biomes |
|---|---|---|---|
| stone circle | 1 of 6 | 1 in 36 | every biome with vegetation features (the outline gives no per-biome split) |
| well | 1 of 6 | 1 in 36 | same |
| witch hut | 1 of 6 | 1 in 36 | same |
| outside stalagmite | 1 of 6 | 1 in 36 | same |
| foundation | 1 of 6 | 1 in 36 | same |
| monolith | 1 of 6 | 1 in 36 | same |

Not in this list: hollow tree (its own roll, 1 in 24 per chunk), hollow stump and fallen hollow log (no list entry, not generated), hanging roots (underground step, separate).

Port (done): one feature `twilight_forust:small` placed with chance 6 (1 in 6 per chunk). Its Rust type picks one of the six with the random source (uniform, `next_int_bound(6)`), then runs that shape. Result: one small feature per chunk at most, as in the original. Hanging roots stay a separate underground placement. Biome entries and JSON for the six separate features are gone (gen_world.py clears the folders).

Foundation reading: the edge loop runs `ht` cells (exclusive upper bound), so each edge column is 1 to 4 blocks tall starting one below the origin. Stone variant: plain stone, alternate (andesite here, identity unverified) with chance 1 in (cy + 1). Interior: planks one below the origin with chance 2 in 3. Basement (chance 1 in 2): interior air at 3 and 4 below the origin, chest at 4 below, chest chosen in the interior.

Monolith reading: footprint 2 by ht by 2 must be air or plant. Corner heights from the direction table in section 6; top cell of the tall corner is lapis block, the rest obsidian. Ravens not placed (entity spawns outside this port's feature hook).

Foundation decision (tf-features-5): section 4 names the alternate stone only as "other variant", with no block id or metadata, so no vanilla block is confirmed. Port uses plain mossy cobblestone for the alternate (andesite removed). Revisit if the source's variant id is read.

Witch hut (tf-features-5): `small/hut.rs`, pure over the probe. Footprint check 5 by 7 by 6 (air or plant). Floor, walls with a door gap, a three-step pitched roof and the spawner at (3, 1, 3) are built from loops over the outline's ranges. Simplified: the outline's per-cell roof-stair and randStone variant lists are not transcribed, so the roof is plain planks and the walls use stone and stone bricks. Spawner: the feature hook sets `mob_spawner` block entity with SpawnData entity `twilight_forust:skeleton_druid`, the same pattern structures.rs uses. Unverified: exact cell lists and block identities of the source.

Canopy mushroom (tf-features-5): `small/canopy_mushroom.rs`, section 2n. Stem, cap disc and branches as in 2n; the branch end point uses `trees::offset` (angle in turns, tilt 0.2), not verified against the part F point rule. Cap and stem are one block (brown or red mushroom block, 1 in 3 red), with face properties: cap interior has up only, cap rim faces the outward sides, stem has no faces, branch lines have all six. Decision: face meaning follows the legacy meta codes (1 to 9 rim positions, 5 interior, 10 stem, 15 branch). Firefly (2n-firefly) not placed. Biome: mushrooms, chance 1 in 5 (0.2 from the outline). Placed only where the whole shape fits the chunk probe.

Not done: hollow log and hollow stump (no decorator entry).

## 16. Small-feature fixes (tf-features-6)

- Witch hut (section 13), rebuilt in `small/hut.rs`. Footprint: the placed box is x 0..6, z 0..6 (7 by 7), y 0..6. The probe checks that whole box, not the outline's 5 by 7 by 6, because the posts at x = 6 and z = 6 overhang into cells the outline check does not cover. Floor: mossy cobblestone (randStone with n = 1, always the alternate), bricks on the z = 0 and z = 6 rows. Walls at y+1 and y+2: stone or mossy cobblestone by randStone (n = 2 and n = 3); bricks on the x = 0 wall at z 2..4; door gap at (3, y+1..y+2, 0). Roof: height 3 minus the distance from x = 3, so the ridge runs along z at y+6, eaves at y+3 over the walls. Slope stairs are oak stairs facing west on the x < 3 side and east on the x > 3 side (the metadata 2 in the outline is the same for every cell and cannot give a pitched roof, so the facing is worked out from the slope). Planks fill under the roof. Spawner at (3, y+1, 3). Not built: the outline's chimney and loft, since section 13 names neither as cells. Unverified: block au, be, am, an identities, the second-half roof ring cells, and the single n = 1 cell at (x+5, y+2, z+4).
- Canopy mushroom: branch end point uses `trees::offset`, which has the same formula as the part F point rule (dx = sin(a) sin(t) d, dy = cos(t) d, dz = cos(a) sin(t) d, angle in turns, tilt in units of pi, rounded). The part F text says both "round" and "truncated"; the code rounds. Firefly now placed (2n-firefly): side from a die of 4, height 3 plus die of 7, placed only into air, block `twilight_forust:firefly` meta 0 (default state), placed before the branches as the outline orders it.
- Well (section 12): roof edge cells are oak slabs (bottom), centre planks. Ground list in the outline is dirt, grass, gravel, stone; the probe cannot tell gravel or stone from other solid blocks (classify maps them to Cell::Solid), so the shaft test is looser than the outline. Treasure chest faces west: decision, the outline gives no chest facing; the chest sits beside the shaft and the alcove opens toward the well column.
- Foundation (section 4): basement chest cell is 1 + rand(sx - 1) and 1 + rand(sz - 1), the outline's inclusive range [1, sx - 1]. The previous code used sx - 2 and dropped the top cell.
- Stalagmite (section 2): the outline's block is "block w" (unverified). The ore choices in section 1 belong to makeRandomOreStalactite, the ore-hill decorator, which the outside stalagmite does not use. Stone kept.
- Contract scenarios: no open world or generation attribute in tmp/qa/cc-now.txt (the only hit is magic_map "biome colours", a render attribute), so no contract_scenarios_x_world.py was written.
