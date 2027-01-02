# Twilight Forust outline, part I: the tower (structure pieces)

Scope: `twilightforest/structures` pieces for the tower only (main, wing, bridge, beard, beard-attached, outbuilding, all 10 roofs, the wood picker, the decorator record). The dark tower (`darktower/`) is out of scope (see part J).

Source: `assets/decompiled/TwilightForest/twilightforest/structures` (class files carry a TF prefix). Block names are the plain vanilla 1.4.7 names from `target/fleet/slices/names-147.md`. Base-class helpers (`getValidOpening` tail, `offsetTowerCoords`, `makeStairs`, `makeWindows`, `placeTreasureAtCurrentPosition`, `placeSpawnerAtCurrentPosition`, `generatePaintingsOnWall`, `getRandomWallSpot`, `getStrongholdStones`, the TF creature table, the TFTreasure tables) live outside these files: **unverified** beyond the call sites.

Local coordinates: a component has its own (x, y, z) box from (0,0,0) to (size-1, height-1, size-1). `y=0` is the floor level. Direction is a 0..3 facing; `(base facing + rotation) % 4` gives a child's facing.

## Blocks used by role (for the port)

| Role | Block (plain name, meta) | Notes |
|---|---|---|
| Foundation under tower, outbuilding base | cobblestone | |
| Wall fill, roof body, floors | planks, meta 2 (birch) | oak (meta 0) on some floors |
| Windows, floor-mix pattern | glass | |
| Cobweb fill | cobweb | |
| Mossy wall | mossy cobblestone | |
| Bookshelf walls | bookshelf | |
| Torches | torch | |
| Ladder (meta = facing) | ladder | |
| Vine | vine (meta bits 1/2/4/8 = facing) | |
| Potted plant | flower pot | holds sapling, brown mushroom or red mushroom |
| Planter soil | sapling (meta 0-3), brown mushroom, red mushroom | |
| Wall slab | stone slab (meta 0; meta 5 for the stone-brick slab), double stone slab | |
| Roof rim and trim | wooden slab, meta 2 (birch) | the "R" trim of the earlier pass |
| Roof wedge | double wooden slab, meta 2 | |
| Roof stairs | birch stairs | |
| Iron fence (roof rim, table legs, lich column) | fence | |
| Chain columns (skeleton room, hanging chains) | iron bars | hanging chains **unverified** |
| Stone brick accents (stronghold walls, well and stair-well ring) | stone bricks, meta 0 plain, 1 mossy, 2 cracked | |
| Stairs (treasure ring) | oak stairs (**inferred**) | |
| Spawner | mob spawner, mob name per room | |
| Chest | chest (treasure) | |
| Liquid | lava source (1 in 4), water source | source blocks, not flowing |
| Table top | wooden pressure plate | |
| Furniture / web | cobweb | |

## 1. ComponentTFTowerMain (the tower core)

- Extends the wing class. Size **15** (x and z). Height **55 + rand(32)** (range 55..86).
- Facing: from the parent (base facing).
- Roof: `makeARoof` (see roofs below) first.
- **Wing ring, three passes over the four walls** (`getValidOpening(rand, side)` picks a door spot on each side; each pass tries a big wing then a smaller fallback):
  - Pass A (four sides): dest y raised +20 if below height/2. Child height = min(21 + rand(10), height - dest_y - 3). Try size 9, fallback size 7.
  - Pass B (four sides): dest y raised +10 if below height/2. Same child height rule. Try size 9, fallback size 7.
  - Pass C (four sides): child height = min(7 + rand(6), height - dest_y - 3). Try size 5, fallback size 3.
  - Outbuildings (four sides): dest from `getOutbuildingOpening`: side 0 at x = size-1, z = 6..13; side 1 at z = size-1, x = 1..11; side 2 at x = 0, z = 1..8; side 3 at z = 0, x = 3..13. Child height 11 + rand(10). Child size 7 or 9 (7 + rand(2)*2). Placed as outbuilding.
  - Sixteen small wings: side = i % 4, child height 6 + rand(5). Try size 5 with chance 1/3 first, otherwise (or on failure) size 3.
- Floor build: outer shell (box 0..size-1 by height-1 by size-1), stronghold stone walls, hollow inside. Foundation ring at y=-1 under the whole footprint is cobblestone. Sky light nulled. If `height - highestOpening > 15` then `highestOpening = height - 15`.
- Then in order: stairs, openings (door cut-outs), stair-floor decoration, stairway crossings, lich room, paintings.
- **Stairway crossings**: `flights = highestOpening/5 - 2`. Start at flight index 2 or 3 (rand 2), step 1..5 per flight (rand). Each `makeStairCrossing(flight i)`:
  - Facing rotated by 1 on even flights; the facing is restored after the crossing.
  - Floor deck at y = 5*i: planks 3 x 7 (meta 0 or 2, 50/50), x 6..8, z 4..10.
  - Above it (y+1): a row at x=6, z 3..11 (stone trim, role **unverified**); x=7, z 3..11 open (air); x=8, z 3..11 (trim). Fence and slab accents at (6, y-1, 11) and (8, y-1, 3) with the same planks meta; (5, y+1, 11) and (9, y+1, 3) trim.
  - Spawner at (7, 5i+2, 7). Mob chosen by rand(4): 0 or 1 Skeleton, 2 Zombie, 3 Swarm Spider (spawner name via the creature table).
  - Spawner surround: trim at (6,7), (8,7) for y+1 and y+2 (four blocks).
- **Lich room** (top): `floorLevel = 2 + (highestOpening/5)*5`.
  - **Lich floor** (`makeLichFloor(floorLevel, rotation)`), rotation `(highestOpening/5) % 2` quarter-turns, applied to the floor's own coordinate base and restored afterwards. Interior cells fx, fz in 1..13 (13 x 13), at y = floorLevel:
    - Edge strips: at x 1..2 with z 6..12, only z = 6 gets a wooden slab, meta 10 (upper birch slab, **inferred** meta bits); the other cells of the strip are left untouched. At x 12..13 with z 3..8, only z = 8 gets the same slab.
    - Centre 4..10 x 4..10: glass, except the two diagonal corners (4,4) and (10,10), which are birch planks meta 2.
    - Glass 2x2 patches at x and z 2..3 and at x and z 11..12.
    - Every other interior cell (the rest of the 13 x 13): birch planks, meta 2.
    - Air cut (clears blocks) at (3, floor+1, 11), (3, floor+1, 10), (3, floor+2, 11), (11, floor+1, 3), (11, floor+1, 4), (11, floor+2, 3): a notch in each of the two walls.
  - **Lich chandelier** (`decorateLichChandelier`), centre (c, c) with c = size/2, offsets (dx, dz) in the local frame:
    - Level floor+4: fence at 12 cells: (1,0), (2,0), (1,1), (0,1), (0,2), (-1,1), (-1,0), (-2,0), (-1,-1), (0,-1), (0,-2), (1,-1).
    - Level floor+5: fence at (1,0), (0,1), (-1,0), (0,-1); torches at (2,0), (1,1), (0,2), (-1,1), (-2,0), (-1,-1), (0,-2), (1,-1).
    - Level floor+6: torches at (1,0), (0,1), (-1,0), (0,-1).
    - Centre fence column at (c, y, c) from y = floor+5 up to height-2.
    - (The earlier pass called this chain; it is fence and torches.)
  - Paintings: 100 tries on each of 12 wall spots (4 walls x 3 wall rows). Torches: 10 tries per wall; each needs air at y and y+1 and no entity in a 1x2x1 box; placed as a torch attached to the wall (meta 5).
  - **Boss spawner** at (size/2, floor+2, size/2): the boss spawner block, meta 1 (lich). The position is **carried over, not re-read this pass**.
- **Paintings** (`makeTowerPaintings`): 10 tries on each of 12 wall spots (outer shell, 4 walls x rows y=0..3 at offsets 0,1,2,3 with spots at 0/32/48 along the wall). Painting pass only.

## 2. ComponentTFTowerWing (the general wing)

Constructor: size, height, facing, default openings toward the back side only (`openingTowards` = [F,F,T,F]).

### 2.1 Size classes and recursion
- Build-time child placer: first adds an opening at (0, 1, size/2) facing 2. Then roof (see roofs), beard, and if size > 4: for each side i != 2 (skip the back), try child size `size-2`, height `height-4`; if that fails and size > 8, try size `size-4`, height `height-6`; if that fails, size `size-6`, height `height-12`.
- `makeTowerWing(list, rand, index, x, y, z, wingSize, wingHeight, rotation)`:
  - Refused if wingHeight < 6.
  - With chance 1/6 it becomes a **bridge** instead (`makeBridge`).
  - Otherwise place a wing. If it intersects an existing piece (not this one), with chance 2/3 try a bridge; else fail.
  - On success: add to list, build it, record an opening at (x,y,z) facing `rotation`.
- Bridge: bridge box offset 3 along the facing. If wingSize == 3 and wingHeight > 10, the height becomes 6 + rand(5). Refused if the bridge box or its wing box hits another piece.
- Adding an opening: sets the opening's direction flag, raises `highestOpening` to dy, stores the opening.
- `isDeadEnd()`: exactly one opening. `hasExitsOnAllWalls()`: all four direction flags set. `hasStairs()`: `highestOpening > 1`.

### 2.2 Beard and roofs (called from the build placer)
- Beard: "attached" if the parent's floor is below this wing's floor; attached beard is `ComponentTFTowerBeardAttached`, else `ComponentTFTowerBeard`. Index+1.
- Roof: if the parent's top is above this wing's top, use the attached roof set; else the freestanding set.

### 2.3 Floors and ladders
- Openings: each recorded opening clears (dx,dy) and (dx,dy+1) to air; clears the block above if it's not air by setting planks meta 0; fixes light on the outside face.
- `decorateThisTower(rand)` uses a decoration RNG seeded from the world seed and the wing's x and z. If size > 3: **dead end** -> `decorateDeadEnd`; else `decorateStairTower`.
- **Dead end** (`decorateDeadEnd`): floors = (height-1)/5; floorHeight = height/floors. Floor slabs at each interior level i (i = 1..floors-1): planks meta 2 across the interior (1..size-2). If floors > 1: first floor uses ladder dir 3 (up), and a ladder column from floor to floor is a ladder in the wall at `getLadderX/Z(dir)`. Middle floors rotate the ladder dir by +1 each level. Top floor has no up-ladder. Single-floor dead ends: one room with no ladders.
- Ladder positions by direction: dir 0 -> (size-2, size/2-1); dir 1 -> (size/2+1, size-2); dir 2 -> (1, size/2+1); dir 3 -> (size/2-1, 1). Ladder meta = facing of the wall.
- `decorateFloor(floor, bottom, top, upDir, downDir)`: draws an up-ladder (if upDir > -1) from bottom to top, a down-ladder (if downDir > -1) from bottom-1 to bottom+1, then one room type, chosen in this order, each only on its condition:
  1. Well: 1/7 chance, only when downDir == -1.
  2. Skeleton room: 1/7, only when downDir == -1.
  3. Zombie room: 1/6, only when downDir == -1.
  4. Cactus room: 1/5, only when downDir == -1.
  5. Treasure chest room: 1/4, only when downDir > -1.
  6. Spider webs: 1/5 (any floor).
  7. Solid rock: 1/12, only when downDir > -1.
  8. Full library: 1/3.
  9. Library (plain): otherwise.

  A room type is picked by a chain of `else if` gates: a roll that fails a gate moves to the next gate. The effective chance is the first gate in this order that passes its roll and its downDir condition.

### 2.4 Room types (in the order above)
- **Well** (`decorateWell`): centre (size/2, bottom, size/2). Liquid at the centre: lava source 1 in 4, else water source. When size > 5: eight stone bricks (meta 0) form the ring around the centre at y = bottom (the 3 x 3 minus the centre); four stone slabs (meta 5) sit on the four corners of that ring at y = bottom+1. The liquid at the centre is at y = bottom, and a second liquid source sits directly under the centre at y = bottom-1 (also when size <= 5).
- **Skeleton room** (`decorateSkeletonRoom`): skeleton spawner at (size/2, bottom+2, size/2). Then up to size+2 random iron-bar columns (x and z random in 2..size-3) from `bottom` to `top`, each dropped if it is within 1 of another column (no adjacent columns). The centre cell is kept free. Then a ring of stone bricks on the wall ring at y = top-1, skipping window and ladder cells (the exact block for that ring is **unverified**; earlier pass read it as an unnamed stone-type block).
- **Zombie room** (`decorateZombieRoom`): zombie spawner at (size/2, bottom+2, size/2). On floor (y = bottom) each interior cell not window/ladder gets a 1/5 chance of brown mushroom. Then size-1 attempts of pillars: at random x, z (2..size-3) not clashing, a block at bottom, a stone slab (meta 2) at bottom+1, and an accent block at bottom+2 (the pillar blocks are **unverified**).
- **Cactus room** (`decorateCactusRoom`): floor of sand (meta 0) at bottom-1 across the interior; top layer 1/4 chance per cell (not window/ladder) of a dead bush at bottom. Then size+12 attempts of cactus columns (height bottom to top), not colliding with each other (the centre stays free).
- **Treasure chest room** (`decorateTreasureChest`): only with downDir > -1. Centre has four stairs around (facing north, west, east, south) at y = bottom and at y = top-1 (upside-down +4 meta). Centre block at bottom and top-1 = planks (meta 0), plus four corner planks when size > 5. Walls at size > 5: a column of trim at four corners from bottom+1 to top-2. Chest at (size/2, bottom+1, size/2) with the **tower room table** (TFTreasure field `tower_room`). The earlier leftover `while` loop does nothing: drop it.
- **Spider webs** (`decorateSpiderWebs`): for each y in bottom..top-1: web (cobweb) chance is `top - y + 2` (placed when rand(chance) == 0), on every interior cell that is not a ladder cell. Then 1/5: spawner at (size/2, bottom+2, size/2) with spider name rand(4): 0 "Spider", 1 hedge spider, 2 swarm spider, 3 "CaveSpider" (spawner via the creature table). Else `decorateFurniture`.
- **Furniture** (`decorateFurniture(bottom, freeSpace)`): 2/3 chance of a table at the centre: fence block with a wooden pressure plate on top, at y = bottom and bottom+1. Then four 1/3 chances (only if freeSpace > 1) of an oak stair facing each of the four directions at centre +1 / +1 / -1 / -1 offsets, at y = bottom (stair meta = facing).
- **Solid rock** (`decorateSolidRock`): fills the interior with stone (meta 0), each cell with 8/9 chance, not ladder cells, for every y in bottom..top-1.
- **Library treasure** (`decorateLibraryTreasure`): one chest at the first of four interior corner-ish cells (2,1), (size-2,2), (size-3,size-2), (1,size-3) that is not on a ladder, at y = top-2. Uses the **tower library table** (TFTreasure field `tower_library`).
- **Plain library** (`decorateLibrary`): bookshelves on the interior wall ring at y bottom..top-2, skipping window and ladder cells. Then 1/2 (size>5) library treasure, 1/2 (size>5) furniture.
- **Full library** (`decorateFullLibrary`): bookshelves over a diagonal-cross pattern on each floor (cells where (x odd and z between x and size-x-1) or (z odd and x between z and size-z-1)), skipping window, opening and ladder cells. Then 1/2 (size>5) library treasure.
- **Trap** (`decorateTrap`): never called. Drop it.
- **Stair tower** (`decorateStairTower`): if `height - highestOpening > 8`: base = highestOpening + 3, floors = (height-base)/5, floorHeight = (height-base)/floors. Floor slabs at each floor (interior ring of planks meta 2) at base + floorHeight*i. A ladder from base-2 to base-1 at dir 3. Middle floors as in dead end. Top floor has no up-ladder. Then, if base > 8, one of four top decorations at y = base+1: chandelier, hanging chains, floating books, or floating vines.
  - Else (no room above the opening): one decoration at y = height: size > 5 chooses among four (chandelier, chains, books, vines); size 4..5 among three (chains, books, vines).
  - Always finishes with `decorateStairFloor`.
- **Stair floor** (`decorateStairFloor`): only if size > 5. 1/3: stair well (size > 7 gives the full ring, else the centre only). Else 2/3 chance (or always if size >= 15): planter.
- **Chandelier** (`decorateChandelier(decoTop)`): only if decoTop >= 8 and size >= 8. Centre column at (size/2, cy..decoTop-2) where cy = decoTop - rand(decoTop-7) - 2. A plus-shaped cross of fence blocks at cy, and four diagonal accents at cy+1, with torches; a fence column down to decoTop-2. (Same pattern as the lich chandelier in part I section 1, from the first 30 lines read; the rest is **unverified**.)
- **Hanging chains** (`decorateHangingChains`): size+2 attempts; x,z in [filled, size-filled-1] where filled = 2 (size < 15) or 4. Chains (iron bars) from decoTop-2 down; length 1..(decoTop-7). Each chain ends with a hanging ball from a 10-way table (see below). Non-colliding with other chains (no adjacent).
  - Hanging-ball table (rand 0..9): 0 iron block, 1 bookshelf, 2 netherrack, 3 soul sand, 4 glass, 5 lapis block, 6 silverfish stone meta 2 (**inferred**: monster egg, stone-brick kind), 7-9 glowstone.
- **Floating books** (`decorateFloatingBooks`): size+2 attempts (same placement rule as chains). Shelf column from decoTop-2 down; bottom = 2 + rand(decoTop-7); top = rand(bottom-1) + 2; bookshelves from y=top to bottom at decoTop - y.
- **Floating vines** (`decorateFloatingVines`): size+2 attempts (same placement). Each column: mossy cobblestone at each y, with vines on all four outer faces at each y. Then, from `highestOpening+3` to decoTop-2, each side has 1/3 chance per cell to place a vine on the inside wall face.
- **Vine meta** by facing: `(facing + vineDir) % 4` mapped to meta 8, 1, 2, 4 (vanilla vine bit mask).
- **Stair well** (`decorateStairWell`): centre (size/2, 1, size/2). Liquid at the centre y = 1 (lava source 1 in 4, else water source); a second source under it at y = 0 (always). Size > 7: the same ring as the well, shifted to y = 1: stone bricks (meta 0) at the 8 ring cells on y = 1, stone slabs (meta 5) on the four corners at y = 2.
- **Planter** (`decoratePlanter`): centre x,z = size/2. Stone slabs (meta 0) at the four orthogonal neighbours at y = 1 (c+1, c), (c-1, c), (c, c+1), (c, c-1). Size > 7: double stone slabs (meta 0) at the four diagonals at y = 1. Grass block at the centre at y = 1. Then a plant chosen by rand(6): 0..3 sapling (meta 0..3), 4 brown mushroom, 5 red mushroom. Saplings and mushrooms are grown once (growth tick). The plant then sits in a flower pot at y = 2 (the pot replaces the bare plant cell; the pot holds the same plant).

### 2.5 Windows, openings and walls
- `isWindowPos(x,z)`: four wall-middle cells: (1, size/2), (size-2, size/2), (size/2, 1), (size/2, size-2).
- `isWindowPos(x,y,z)`: a window at the wall middle is cut unless the facing toward that side is open; at y = 2, 3 and (if height > 8) y = height-3, height-4.
- `isLadderPos(x,z,up,down)`: true at either ladder column.
- `makeWindows(sbb, smallWings = size < 4)`: glass windows at the cells above.
- `isOpeningPos(x,y,z)`: any cell at an opening's inside position (x,z) and (y or y+1).
- Interior of a wing is air. The outer shell uses the stronghold stone picker (see section 4 of part H): stone bricks, 20 % cracked, 30 % mossy, 5 % silverfish stone, 45 % plain.

### 2.6 Wing build
- Shell: stronghold stone walls over the box, interior cleared. Sky light nulled.
- If `highestOpening > 1` build stairs (base class).
- `decorateThisTower`, `makeWindows`, `makeOpenings`.

## 3. ComponentTFTowerBridge

- Size 3 x 3 x `height`, facing from the parent. `dSize` = the requested child size; `dHeight` = the requested child height.
- Build: a 3 x 3 box: a row of fence at y=2 on the two outer z rows; stone bricks (meta 0) at y=0..1 with stone-brick trim at (x, -1, 1) and two side posts at (-1, -1, 1) and (3, -1, 1); a 3-cell floor at y=0 (rows z=0,1,2); the middle is cleared (1,1,2,2,1 box). Ends with one child wing of size `dSize`, height `dHeight`, at offset (2,1,1) facing the bridge direction, via `makeTowerWing` with rotation 0.
- Bounding box for collision: `getWingBB` = the child box from the bridge end.
- Wing vs bridge chance: see `makeTowerWing`.

## 4. ComponentTFTowerBeard (pyramid base under a wing)

- Size = wing.size - 2. Height = size / 2 (integer).
- Box: sits under the wing, one block lower, inset 1 from the wing walls.
- Build: pyramid. For y in 0..height: a layer at y = height - y covering x,z in [y, size-y-1], filled with stronghold stone (the picker). Layers shrink inward as they rise; the bottom is the widest.

## 5. ComponentTFTowerBeardAttached (beard against a parent wing)

- Same height rule. Box sits under the wing's west-to-east extent but offset to the wing's side.
- Build: for y in 0..height: a layer at y = height - y, x=0 side blocks with (min = y+1, max = size-y). One-sided pyramid that hugs the attached wall. Stronghold stone.

## 6. ComponentTFTowerOutbuilding (side hut)

- A wing with no beard.
- `makeTowerWing` only recurses when the child's y > 7.
- Build: floor ring at y=-1 across the size x size footprint in cobblestone, then the normal wing build.
- Outbuildings are placed only by the main tower's outbuilding pass (see section 1).

## 7. Roofs

Roof base (`ComponentTFTowerRoof`): size and height per subclass; `fits(parent, list)` returns true if the roof's box is claimed only by the parent wing (no other piece there).

Roof selection (decided in `ComponentTFTowerWing`):

- **Attached** (the parent's top is above this wing's top), tried in this order, first fit wins:
  1. Gable forwards: skipped with chance 1/32.
  2. Slab forwards: skipped with chance 1/8.
  3. Attached slab: skipped with chance 1/32.
  4. Fence (always tried if still unset).
- **Freestanding**, tried in this order:
  1. Pointy overhang: skipped with chance 1/8.
  2. Stairs overhang.
  3. Stairs.
  4. Slab: skipped with chance 1/53.
  5. Fence (always).

Roof materials: planks meta 2 for bodies, wooden slab meta 2 (birch) for the trim and rim, birch stairs for stair roofs, double wooden slab meta 2 for the slab-forward wedge. The earlier pass had these as unidentified "R", "Q" and "ca"; they are resolved here.

- **Roof base cap** (`makeCapBB`): box = wing footprint, height = roof height. `makeOverhangBB`: footprint grown by 1 on x and z. `makeAttachedOverhangBB`: grown by 1 on the two sides that face the wing.
- **RoofFence**: size = wing.size, height 0. Rim of fence blocks at y=1 around the perimeter (x or z = 0 or size-1).
- **RoofAttachedSlab**: same as the slab roof but the connected cap (below); slab meta 2.
- **RoofGableForwards**: size = wing.size + 2; height = size. Slope change = 3 if size > 10, 2 if size > 6, else 1. Each layer y: if y < slope change, the layer is the full width shrinking by 1 each side; otherwise the layer is shrunk by (y+slope)/2 each side. Body planks meta 2; wooden slab trim at the two gable corners. Top of the gable at `size + 1 - slope`: two trim blocks and one planks block at the apex, plus a short stub.
- **RoofPointy**: size = wing.size, height = size. Same slope rule as Gable. The body is planks meta 2 with an edge ring of wooden slab trim at the corners (x and z at min or max) on y+1, plus a mid-edge trim at the midpoint on even coordinates when the mid is not min+1. A pointed pyramid.
- **RoofPointyOverhang**: Pointy with size = wing.size + 2 and footprint grown by 1 (overhang).
- **RoofSlab**: size = wing.size, height = size/2. Stepped cap: for y in 0..height, the layer spans [2y, size-2y-1]. Interior planks meta 2; the outer ring is wooden slab trim (meta 2).
- **RoofSlabForwards**: size = wing.size + 2, height = size/2, footprint overhang (attached). Layers as the slab roof, but the front edge ring is double wooden slab meta 2 instead of trim.
- **RoofAttachedSlab** (connected cap): for y in 0..height-1, layer spans x in [0, max], z in [2y, max]. Interior planks meta 2; the back row and two side rows are wooden slab trim (meta 2). Used against an attached wing.
- **RoofStairs**: facing fixed at 0. size = wing.size; height = size/2. For each layer y: the outline is a square inset by y. The four edges are birch stairs (facings 0, 1, 3, 2 for the west, east, north and south edges; meta +4 at the top to flip). Corners are wooden slab trim (meta 2). Interior planks meta 2.
- **RoofStairsOverhang**: RoofStairs with size = wing.size + 2, height = size/2, footprint overhang by 1 on each side.

## 8. StructureTFTowerWoods (the wood picker for walls)

- A block picker used by the stronghold-stone fill call. Given `isWall`:
  - Not a wall: the cell is cleared (air).
  - A wall: the tower wood block (the Twilight block, see part A). Its meta is chosen per cell:
    - rand < 0.10: meta 2.
    - rand < 0.20: meta 3.
    - rand < 0.225: meta 4.
    - else: meta 0.
  - So roughly 10% meta 2, 10% meta 3, 2.5% meta 4, rest meta 0.

## 9. StructureTFDecorator (plain record)

- A data record with 12 int fields: block and meta; accent and meta; stair and meta; fence and meta; pillar and meta; platform and meta. No logic. The port uses a small struct with the same six role pairs. Values are set by the calling code outside these files (**unverified**).

## Chests and treasure

- Two tables: the **tower room table** (TFTreasure field `tower_room`, the treasure chest room) and the **tower library table** (TFTreasure field `tower_library`, library treasure). Their contents are in TFTreasure, outside these files: **unverified**. Port: one loot table per name, filled from the contract.

## Creatures (spawners)

- Skeleton room: skeleton spawner. Zombie room: zombie spawner.
- Stair crossing: skeleton (2 of 4), zombie (1 of 4), swarm spider (1 of 4).
- Spider room: spider, hedge spider, swarm spider, cave spider, one of four (1 of 5 rooms).
- The lich / boss spawner at the top: the boss spawner block, meta 1 (lich).

## Oddities and bugs

1. `decorateTreasureChest` ends with a `while` loop that does nothing. Port: drop it.
2. `decorateTrap` is never called. Port: drop it.
3. In `decorateFloor` the room chain is a series of `else if` gates; a roll that fails one gate falls to the next. The port must keep the same order so the chances match.
4. `makeStairCrossing` swaps the wing's facing and then restores it; the port must restore the facing after the crossing.
5. `getOutbuildingOpening` has the outbuilding x/z ranges per side; they are not symmetric. Port the table as written.
6. The stairs roofs (`RoofStairs` and `RoofStairsOverhang`) both force facing 0 (not the wing's facing). Looks deliberate. Port as written.
7. `decorateFloatingVines` uses a fixed wall rim of `size-2` on the far side; a wing of size 3 gets no vines (the loop range is empty). Harmless.
8. The lich floor's two corner cells are the same birch planks with different glass and planks rules (section 1): port them as two blocks.
9. The lich floor's edge slab (wooden slab, meta 10) is the only one of its kind; port with that meta as read.

## Unclear / unverified (summary)

- Still **unverified**: the boss spawner position at the lich room; the chandelier beyond its first 30 lines in the wing; the hanging-chain block (iron bars assumed from the chain roles); the pillar block in the zombie room; the stone-brick ring in the skeleton room; the stair-crossing trim block; the treasure-room stair block (oak assumed).
- Base-class helpers and the TFTreasure, creature and tower-wood contents: outside these files, **unverified**.
- Exact decorative sizes (`getValidOpening`, `makeStairs`, `makeWindows`): not in these files, **unverified**.
