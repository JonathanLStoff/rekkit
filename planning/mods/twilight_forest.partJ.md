# Twilight Forust part J: Dark Tower (outline, clean room)

Source: assets/decompiled/TwilightForest/twilightforest/structures/darktower/ (15 classes) plus structures/EnumDarkTowerDoor and structures/StructureDecoratorDarkTower. Behaviour written in our own words. Block names are the plain vanilla 1.4.7 names from `target/fleet/slices/names-147.md`; Twilight blocks use the names in `twilight_forust.partA.md` (tower device, tower wood, TF log, TF plant). Coordinates are local to each component (x east-west along the wing, y up from the floor, z along the wing), and each component is rotated by its coordinate base mode.

## Shared vocabulary

- Wing: a tower piece with a square footprint of `size` by `height`. The base class is a tower wing with a fixed size of 5 by 5 for bridges and balconies.
- Deco: every piece takes its materials from the parent's decorator (StructureDecoratorDarkTower). Four roles are used: the main block (blockID/blockMeta), an accent block (accentID/accentMeta), a fence (fenceID/fenceMeta), and a one-off device block. A decorator that is not set falls back to the parent's deco.
- Fill helper: "fill box" sets every cell of a box to one block. "Set" places one block at one cell. Both respect the structure bounding box.
- Random: decoration uses a seeded random built from world seed, the component's min x and min z, so it is stable per placement (exact formula: world seed + minX*321534781 xor minZ*756839, as written).
- Opening: a door gap in a wall. Each opening has a type from EnumDarkTowerDoor (see below).

## EnumDarkTowerDoor

Three door kinds: VANISHING, REAPPEARING, LOCKED. Vanishing doors are the default for the wing openings (behaviour: **unverified** until the door methods are read). REAPPEARING is used by the entrance and the balcony openings. LOCKED is used only by the main tower's link to the large tower (the locked door that needs a key).

## StructureDecoratorDarkTower

Holds the four material roles above and a random source for picking a variant. Chooses which set of materials the tower uses. Exact material ids: **unverified**.

## ComponentTFDarkTowerBalcony (extends tower wing, 5 x 5)

- Created with a size of 5 and a height of 5, facing a direction. Adopts the parent's deco.
- Build (local coordinates, box from (x0,y0,z0) to (x1,y1,z1)):
  - accent floor: box (0,0,0)-(2,0,4), accent block.
  - main floor inset: box (0,0,1)-(1,0,3), main block.
  - fence rail: box (0,1,0)-(2,1,4), fence.
  - two accent posts at (2,1,0) and (2,1,4).
  - a box (0,1,1)-(1,1,3) cleared to air (the walk-through space).
- Creatures, chests: none.

## ComponentTFDarkTowerBeard (not a wing; a skirt under the tower)

- Height = size / 2. Placed at the base of a wing, one storey below the wing's floor.
- Builds a hollow frame of the tower wood, meta 1, around the perimeter. Each edge column is filled from the top down to a depth set by the distance to the nearest corner, shortening toward the corners (a stepped skirt). Minimum depth 1.
- Chests, creatures: none.

## ComponentTFDarkTowerBossBridge (extends Bridge)

- Its wing is a Boss Trap (below). Creates it with the given index, size, height and direction. Adds an opening on its own wall.

## ComponentTFDarkTowerBossTrap (extends Dark Tower Wing)

- Spawn list index is set to -1 (no mob spawning from the generic list).
- Adds one opening on its side at (0, 1, size/2) facing 2. Adds a beard.
- Balconies: for each of the 4 sides except side 2, a balcony is placed with a 50% chance (a coin flip; placed when the flip is false), at height 1 on that side's valid opening.
- Roof: none (no roof is made).
- Build, in order:
  1. Encased walls over the full box (0,0,0) to (size-1, height-1, size-1).
  2. Clear the inside, box (1,1,1)-(size-2, height-2, size-2).
  3. Cut the openings.
  4. Boss-trap floors (`addBossTrapFloors`, bottom level 4, top level height-1):
     - Full floor at level 4 (`makeFullFloor` with the call arguments 3, 4, 4; the meaning of the first argument is **unverified**).
     - Stairs down at level 4, facing rotation 3, on rows size-2 and size-3.
     - Stairs down at the top level (height-1), facing rotation 1, on rows size-2 and size-3.
  5. Destroy holes with `destroyTower(x, y, z, amount)` (see the destroy rule under the Wing section). Calls and amounts, in order:
     - (5, height+2, 5) amount 4.
     - (0, height, 0) amount 3.
     - (0, height, 8) amount 4.
     - (5, 6, 5) amount 2.
  6. Floor slab: box (1,0,1)-(size/2, 0, size-2) of the main block. A clear layer box (1,1,1)-(size/2, 1, size-2) (air).
  7. Device block at (5,1,5): tower device, meta 10 (ghast trap, idle).
  8. Redstone wire (meta 0) at (5,1,6), (5,1,7), (5,1,8), (4,1,8), (3,1,8).
  9. Wooden pressure plate (meta 0) at (2,1,8).
- Creatures: no spawn list (see spawn index -1). The ghast trap is the only trap device here.
- Chests: none in this class.

## ComponentTFDarkTowerBridge (extends tower wing, 5 x 5)

- Keeps the given bridge size (dSize) and height (dHeight).
- Building it: makes one child wing at local (4,1,2), rotation 0, with the stored size and height.
- makeTowerWing: refused if the child height is below 6, or if the child top would pass world height 255. Child is a Dark Tower Wing. Rejected if the child's bounding box hits another component (other than this bridge). Adds an opening on the bridge wall.
- Build: a solid box (0,0,0)-(size-1, height-1, size-1) of main block; accent lines on all four edges at y=0 and y=height-1 (accent block, 4 runs along x); sky light nulled for the box; inner cavity (0,1,1)-(size-1, height-2, size-2) cleared.
- getWingBB: bounding box of the child wing at its offset position.

## ComponentTFDarkTowerEntrance (extends Dark Tower Wing)

- Build: calls the wing's own setup, then adds two REAPPEARING openings: one on the wall at (size/2, 1, 0) facing 1, one at (size/2, 1, size-1) facing 3.
- Makes no beard.
- Generation: encased walls over the full box; a ring of accent blocks at y=-1 under the whole footprint (below ground); clear the inside (1,1,1)-(size-2, height-2, size-2); sky light nulled; openings cut.

## ComponentTFDarkTowerEntranceBridge (extends Bridge)

- Child wing is an Entrance (not a Dark Tower Wing), made with the same parameters. Adds an opening on its own wall.

## ComponentTFDarkTowerMainBridge (extends Bridge)

- The bridge size is forced to 15, height from the argument.
- Child is the full Main Tower placed 19 blocks out in the bridge's direction. Adds an opening on its own wall.

## ComponentTFDarkTowerRoof (extends tower roof)

- Roof height 12. Size is copied from the wing.
- Build: a fence ring at y=1 around the outer edge of the roof. Accent blocks at the four corners at y=1.
- Spawn list index 1.

### ComponentTFDarkTowerRoofAntenna (extends Roof)

- Central accent column from y=1 to y=9 at (size/2, y, size/2).
- Cross at y=1: accent blocks at the four neighbours of the centre.
- Cross at y=7, 8, 9: accent blocks at the four neighbours of the centre (three layers).
- At y=8: four accent blocks on the diagonal corners of the centre.

### ComponentTFDarkTowerRoofCactus (extends Roof)

- Central column of main block from y=1 to y=9, at the centre.
- Accent cap at (centre, 10).
- Accent branches, all at the centre: y=1 four neighbours; then a branch east (x+1..x+3 at y=7,8,9 with a pattern of steps); a branch north (z+1..z+3 at y=6..8); a branch west (x-1..x-3 at y=5..7); a branch south (z-1..z-3 at y=4..6). Exact branch steps are as written in the source (see the class). A cactus shape: upright trunk with four offset arms.

### ComponentTFDarkTowerRoofFourPost (extends Roof)

- Four antennas, each a small post with a cap, at the four inner corners (size-2, size-2), (1, size-2), (size-2, 1), (1, 1).
- Heights of the four posts: 4, 5, 6, 7 in that order.
- Each post: main-block column from y=1 up to height-1, then an accent cross at height (centre and four neighbours at height+1, with one more block at height+2 above the centre).

### ComponentTFDarkTowerRoofRings (extends Roof)

- Calls the roof base build first (the fence ring at y=1 and the corner accents).
- Central column: main block at (c, y, c) for y = 1..9, where c = size/2.
- Cap: accent block at (c, 10, c).
- Cross at y=1: accent blocks at (c-1, 1, c), (c+1, 1, c), (c, 1, c-1), (c, 1, c+1).
- Ring at y=6 and at y=8 (the same ring shape at both heights): 12 accent blocks on the 5 x 5 square around the centre, minus its four corners and minus the middle of each side. Offsets (dx, dz) from the centre:
  - x = c-2: z = c+1, c, c-1.
  - x = c+2: z = c+1, c, c-1.
  - z = c-2: x = c+1, c, c-1.
  - z = c+2: x = c+1, c, c-1.
- So each ring is the 5 x 5 perimeter with corners removed (12 blocks), with the mid-edge cells present.

## ComponentTFDarkTowerWing (extends tower wing, 931 lines in source) and ComponentTFDarkTowerMain (1091 lines in source)

Fields: keyTower (default false; set by the main tower for chosen small towers), openingTypes (one entry per opening, same order as openings). Constructor (index, x, y, z, size, height, direction).

- Setup: copies parent deco. Adds a VANISHING opening at (0, 1, size/2) facing 2. Makes the roof (makeARoof) and beard (makeABeard).
  - If size > 10: for each of 4 sides, take a valid opening. Child size = size-2. Child height = validateChildHeight(height - 4 + rand(10) - rand(10), size-2), where validate returns (h/4)*4+1. Try a bridge (makeTowerWing, size-2). If that fails and (side == 2 or a coin flip), make a balcony there.
  - Else (size <= 10): 1 in 4 chance of one balcony on a random side.
- makeARoof: random 0..4. 0 or 1 (and default) = Antenna roof; 2 = Cactus; 3 = Rings; 4 = FourPost. Stores the roof class as roofType.
- makeAttachedRoof: fallback tower roofs when no roof was placed (gable, slab, attached slab, fence): the shared tower roof family. Chances 31/32, 7/8, 31/32, always (order as written).
- makeABeard: adds a beard at index+1.
- makeTowerWing (bridge): refused when child height < 8, or when the offset top (dx[1] + wingHeight) > 250. Bridge at offset 5 in the given direction. Refused if its box hits another piece, or if its wing box (getWingBB) hits another piece. Adds the bridge, runs its setup, adds the opening at this wing's wall.
- makeTowerBalcony: balcony at offset 5, refused if it hits another piece, otherwise added with a REAPPEARING opening.
- Build: seeded random from world seed and the component's min x and min z. Encased walls on the whole box; clear interior (1..size-2, 1..height-2, 1..size-2); sky light cleared.
  - If size > 9: half floors from y=4 to height-1.
  - Else: 1 in 3 chance small timber beams; otherwise half floors.
  - Openings are cut.
  - If a seeded coin flip is true AND not a key tower AND height > 8: blobs = 1 (+1 more with another coin flip when size > 9). Each blob: random x in [0,size), y in [2, height-6], z in [0,size); destroyTower with amount 3.
- **destroyTower(x, y, z, amount)** (the rule used by every hole in this tower): radius = rand(amount) + amount. Clears a blob of air of that radius at the centre. Then 3 times: offset the centre by +-(radius-1) on each axis (random sign per axis), apply a netherrack transform blob of radius-1 there, and clear a blob of air of radius-2 there. Result: a ragged hole with nether patches.
- netherTransformBlob: a rounded blob (distance = major axis + half the middle + quarter the minor). Every existing non-air block in it becomes netherrack. Where the cell above is air, a 50% chance of a second block: fire. Each mirrored point is tested once (the earlier note that the (+,+,+) corner was tested twice is fixed in this rewrite: test each point once).
- drawBlob: same blob shape; sets every cell to a given block and meta (air when the block is 0).
- addHalfFloors(bottom, top): spacing 4. Start rotation = (base mode + bottom) % 3 (the modulo-3 is as written). If bottom == 0, bottom = 4. For each level y (bottom, bottom+4, ... below top): rotation += 2 mod 4.
  - If y >= top - 4: full floor. If this is a dead end, a treasure room at this level (decorateTreasureRoom, spacing 4, with the wing's deco).
  - Else: half floor, then a random pick 0..7:
    - 0: reappearing floor when size < 11; for size >= 11 it falls through to 1.
    - 1: spawner room. 2: lounge. 3: library. 4: experiment pulser. 5: experiment lamp. 6: puzzle chest. 7: nothing.
  - Stairs down on the far side at size-2 (and at size-3 when size > 9).
  - After the loop, rotation += 2, and stairs down at the top (height-1) on size-2.
- makeHalfFloor: main block across x in [size/2, size-2], z in [1, size-2] at level y. Accent column at x = size/2 - 1, z in [1, size-2].
- makeFullFloor: main block across [1, size-2] in x and z at y. Accent column at x = size/2 (the flag argument of the call is **unverified**).
- decorateTreasureRoom(rotation, y, spacing): centre (size/2, size/2). Four pillars at the diagonal corners (+-1), spacing-1 high from y+1. Four stairs at y+1 around the centre pointing inward. Fences at y+2 .. y+spacing-2 on the four orthogonal neighbours. Four upside-down stairs at y+spacing-1. Platform block at the centre at y+1. Chest at the centre at y+2 with the **dark tower cache table** (TFTreasure field `darktower_cache`); in a key tower it is the **dark tower key table** (`darktower_key`) instead, and the chest also gets one tower key item (TFItems.towerKey) in a random empty slot (never twice).
- decorateSpawner: frame at (x,z) = (4,5) if size > 9 else (3,4), 3x3 fenced frame. Spawner at (x+1, y+2, z+1). Mob: size > 9 is a coin flip between "Tower Golem" and "Redscale Broodling"; else "Redscale Broodling".
- decorateLounge: two stair groups of three and a block (lever-type block, **unverified**; the earlier pass read it as a block with meta 9) at the centre; positions depend on size (9,4)/(7,3) and (5,4)/(3,3).
- decorateReappearingFloor: a 4x3 fill of the tower device block (meta 0) at (4..7, y, 3..5); two rows of redstone wire at y+1 on z=2 and z=6 (earlier **unverified** name resolved: the block is the redstone wire, meta 0).
- decorateExperimentLamp: sticky piston (meta 1) and redstone lamp (off) at a point, accent blocks, two levers with meta from getLeverMeta.
- decorateExperimentPulser: sticky piston, redstone wire (3 pieces), wooden pressure plate, repeater (off), a lever-like piece. Positions by size.
- decorateLibrary: two small bookshelves at (4,3) and (9,7) positions (size-based), each three stairs and four bookshelves.
- decoratePuzzleChest: 3x3 fenced frame, a platform and tower-wood ring at y+1 and y+3 around the centre, an air gap, a lever, a sticky piston, an accent block; loot chest at (x+1, y+2, z+1) with the dark tower cache table.
- makePillarFrame(width 3, height 3, length 3): pillars at corners and every third cell on each side; stairs on the edges (facing from rotation) at y+1 and top; fence on edges if fenced, from y+2 to top-1.
- putItemInTreasure: finds the chest. If the item is not already present, places it in a random empty slot.
- addStairsDown(rotation, y, sz, spacing): for i in 0..spacing-1, at x = size-3-i: stairs, an accent block under them, and air clearance above.
- addSmallTimberBeams: spacing 4, rotation +1 mod 4 each level. Top level of a dead end: timber floor plus a log treasure room (TF log, meta 3). Other levels: small timber beams.
- makeTimberFloor: floor of logs (beams oriented by the tower facing) over [1, size-2]. Ladders on two diagonal posts with log posts; air cut at (3,y,2) and (5,y,6).
- makeSmallTimberBeams: two long beams at x=2 and x=6, a random cross beam at z in {2, 6}, and ladder posts on two places depending on bottom/top flags.
- pickBetweenExcluding, pickFrom: integer helpers, used for beam placement.
- checkPost: true when a non-air block exists at a spot that is not the accent block with the accent meta.
- makeEncasedWalls(box): the shell of the box. Face cells are the tower-wood blocker pattern (random tower wood variant from the tower wood picker). Edge trims (12 edges) and corners are accent blocks. Cells on two boundaries are accent.
- getValidOpening(side): vertical offset is 5 if size == 19 else 4. Sides 0 and 2 use x at the edge (size-1 for side 0, 0 for side 2), z = size/2. Sides 1 and 3 use z at the edge, x = size/2. y = height - offset.
- Opening types: VANISHING (default), REAPPEARING, LOCKED. Each opening's type is stored in the same index as the opening.
- makeDoorOpening (VANISHING): clears a 5x5 area of sky light; on the wall face, an accent frame (5 tall, 5 wide) and a tower device block (meta 2) in the 3x2 opening.
- makeReappearingDoorOpening: same frame, device meta 0.
- makeLockedDoorOpening: same frame, device meta 2 in the opening, plus four device blocks (meta 4) at the corners of the opening (lock pieces).
- isDeadEnd: true when at most one opening is not REAPPEARING (balconies do not count).
- getLeverMeta(rotation, direction): direction 0 gives 0, direction 1 gives 5; for 2..5 a table keyed by (rotation + base facing) % 4.
- makeNetherburst(radius, iterations, moves, start, rotation): a random walk from the start point, `moves` steps per iteration, up to `radius` out. Each step clears the cell, and each of 6 neighbours that is not air becomes netherrack (1 in 4 chance), with 1 in 2 chance of fire on top. Port must walk by real 3D offsets (the source reuses one table entry for x, y and z: a bug, not kept).
- **Caller of makeNetherburst: none.** The method is defined in the wing class and nothing in the decompile calls it. Dead code: do not port it as a live feature. The live nether hole path is destroyTower (above).

## ComponentTFDarkTowerMain (source 19-1091): setup, floors and key towers

Field: placedKeys (false). Size 19 is inferred from the size checks; the super call was not read (**unverified**).

- Setup: copies parent deco.
  - If index > 0: opening at (0,1,size/2) facing 2.
  - If index < 2: pick a random main side. For each of the 3 other sides: child height = validate(21 + rand(10), 11), small tower wing of size 11.
  - Else (index >= 2): each of the 4 sides gets a boss trap wing (makeBossTrapWing: boss bridge of size 11, height 9, offset 5, opening VANISHING).
  - If index > 0: for each side except 2: dest with y=1, child height validate(21 + rand(10), 11), size 11 wing. Then a beard.
  - Else (index 0): for sides 0 and 2: dest y=1, child height validate(10 + rand(5), 9), entrance tower (makeEntranceTower: entrance bridge with child size 9 and offset 5; VANISHING).
  - If there was a main side: makeNewLargeTower on that side (index+1).
  - makeARoof (only at index < 2; else no roof).
  - **Key placement** (only if not placed and index < 2): collect every Wing in the list with size 9 and the same index. Choose up to 4 at random and set keyTower on them. Each chosen tower gets a key chest (the dark tower key table). If fewer than 4 candidates exist, a warning is logged and the loop stops early. placedKeys = true.
- makeEntranceTower: entrance bridge at offset 5, opening at this wall.
- makeNewLargeTower: MainBridge with size 15, height 56, offset 5, opening type LOCKED.
- makeBossTrapWing: BossBridge size 11, height 9, offset 5, opening VANISHING.
- Build: decoration RNG seeded from world seed and min x, min z. Encased walls, clear interior. For index 0: accent ring at y = -1 under the footprint. Sky light cleared.
  - totalFloors = height / 5. beamMaze = coin flip. centerFloors = beamMaze ? 4 : totalFloors/2. bottomFloors = (totalFloors - centerFloors) / 2. Top starts at topFloorsStartY = height - (bottomFloors*5 + 1).
  - addThreeQuarterFloors(0 .. bottomFloors*5).
  - If index < 2: addThreeQuarterFloors(topStart .. height-1). Else: addThreeQuarterFloorsDecorateBoss on the top, plus five holes (destroyTower): (12, h+4, 3) amount 4, (3, h+4, 12) amount 4, (3, h+4, 3) amount 4, (12, h+4, 12) amount 4, (8, h+4, 8) amount 5.
  - Middle: beamMaze -> addTimberMaze(bottom*5 .. topStart); else addBuilderPlatforms(same range).
  - Openings.
- addThreeQuarterFloors(bottom, top): spacing 5, rotation = (base mode + bottom) % 4. If bottom == 0: large up-stairs at y=0, rotation += 3, a bottom entrance (makeBottomEntrance), bottom += 5. Loop y by 5: isBottom = (y == bottom && bottom != 5); isTop = y >= top-5; isTowerTop = y >= height-7. makeThreeQuarterFloor; if not isTop: large up-stairs at y; if not isTop or isTowerTop: decorateFloor. rotation += 3 mod 4.
- addThreeQuarterFloorsDecorateBoss: same loop, but on non-top floors calls decorateExperiment instead of decorateFloor. Bottom: rotation += 3, bottom += 5.

### Room weights (decorateFloor, seeded random)

Each floor is one room kind. The switch is a random integer, so each weight is a count of eighths or thirds, read from the switch.

- **Top floor** (random 0..2, thirds): aquarium 1/3, botanical 1/3, nether wart room 1/3 (no height check).
- **Bottom floor** (random 0..3, quarters):
  - Aquarium 1/4, botanical 1/4.
  - When the floor's world y (local y + box base y) is above 64: nether wart room 1/4, forge 1/4.
  - When it is 64 or below: the nether wart case falls through to the forge, so forge 1/2 and no nether wart.
- **Middle floor** (random 0..7, eighths):
  - Reappearing maze 2/8 (cases 0 and 1).
  - Unbuilder maze 1/8 (case 2).
  - Aquarium 1/8 (case 3).
  - Botanical 1/8 (case 4).
  - Case 5: nether wart room 1/8 when world y is above 64; when it is 64 or below, it falls through to the lounge.
  - Lounge 1/8 (case 6), plus the case-5 fall-through 1/8 when world y is 64 or below.
  - Forge 1/8 (case 7).

Room builders:
- makeThreeQuarterFloor(y, isBottom, isTowerTop): fills the main block over two of the four quarters (the far half and the near edge strip), an accent line and fence line at the middle (start at z=1 for bottom, z=3 otherwise). On the tower top floor: a small accent/fence/main step and an air gap at the near corner.
- makeLargeStairsUp(y): five steps of stairs rising 1 block each, at x=1..2 with z from size/2+4 down. Main block walls at x=1..3 behind. Steps 1..3 get an accent column with a fence column above them (two fence blocks). Step 0 gets a stair facing the other way.
- decorateReappearingMaze(y): a 6x6 maze (recursive backtracker, seeded from world seed, min x, y and min z). Outer ring is walls. A rotation-dependent 5x5 room in a corner with a short corridor out (table in source). Walls use the main block; heads and pillars the accent block; doors the tower device block (meta 0). Tall 3, head 1, odd bias 2, torch rarity 0, door rarity 0.3. Dead ends (walls on three sides) get decorateDeadEnd: an accent step pair, a torch and a dark tower cache chest (x+1, y+2, z+1 area). (The earlier pass read the torch slot as an unnamed block; the name file gives the torch by position in the source: **unverified**.)
- decorateUnbuilderMaze(y): the far half of the room has a grid of posts (accent pillars at odd/odd cells, fence walls on odd/even cells, height 4), with random gaps in the walls. Five tower device blocks (meta 9) at fixed spots (15,y+2,7), (11,y+3,7), (15,y+2,13), (11,y+3,13), (5,y+3,13).
- decorateLounge(y): a 6x5 room: pillars, a block floor, stairs on two edges, dispenser pillars (stairs, dispenser, stairs) at four spots, stone pillars at two spots, brewing stands and cauldrons, bookshelf walls, a tree planter at (6, y+1, 12) with a random tree (tree types 0..4: oak, birch (3x3 variant), spruce-type, Twilight oak, Rainboak; each tries 100 times).
- decorateExperiment(y) (boss floors): as lounge but with log pillars (TF log, meta 3), a crafting table with an item-frame row of 9 items (borer essence x5, redstone dust, ghast tear) on the front wall, and a 3x3 of 9 item frames with the accent block item (count 1) on the side wall. Obsidian, netherrack and redstone ore make a small cube. Tower device (meta 12, carminite reactor, idle) at the centre top. Levers and sticky piston / redstone lamp (off) are on the walls.
- decorateAquarium(y): a 4x4x13 pillar frame with flowing water in the top, and a 4x4x4 frame with an accent cap and flowing water inside.
- decorateForge(y): pillar and block walls on two edges, 8 furnace pillars (stairs with a furnace on top, with a fuel stack of 4..8 coal with 50% chance), 6 stone pillars, two anvils with random meta 0..15, and a fire pit at (6, y+1, 12).
- makeFurnacePillar: stairs, a furnace block above, 50% chance of a coal stack.
- makeStonePillar: a column of pillar blocks and two stair blocks at the side.
- makeFirePit: four pillar corners, four stairs around, netherrack on the centre and fire on top.
- decorateNetherwart(y, isTop): a 4x4x7 fenced frame, a nether wart block (soul sand base and nether wart), a second frame for a spawner room with a blaze spawner at (6, y+3, 13), and destroyTower amount 2 at (12, y, 3).
- decorateBotanical(y): a 4x4x4 fenced frame with a random plant in four spots (placeRandomPlant: flower pot, random meta 0..11), stairs, a basement treasure chest (TFTreasure field `basement`) at (13, y+2, 4), a crafting table, decorations of redstone-lamp type (meta 9) and a tree planter at (6, y+1, 12).
- placeTreePlanter(treeNum): four pillars and four stairs around a centre block of dirt, then a random tree generator (0 default, 1 variant, 2 plain type, 3 Twilight oak, 4 Rainboak; the first three generator types are **unverified**), attempted up to 100 times.
- makeBottomEntrance(y): three fire pits at (13,3), (3,13), (13,13) plus a 3x3x4 pillar frame at (7,7).
- addTimberMaze(bottom, top): spacing 5. Each level calls makeTimberBeams with floorside = rotating 0..3. makeTimberBeams: three log rows along z at x=4, 9, 14 (TF log meta 3 plus an axis offset), two cross beams at random z in {4,9,14} (not the same as the previous), ladder posts (ladders) at x1, x2, x3 random z in {4,9,14}. On the top floor: a short log ladder with fence rails. On middle floors: a mini ghast spawner (makeMiniGhastSpawner) at (sx, y+2, sz) where sx in {6,7,11}, sz in {6,11,12}; spawner tag: SpawnRange 16, MaxNearbyEntities = world's max, SpawnCount 1, mob "Mini Ghast". Then one redstone lamp (off) at (lx, y+2, lz) with a lever below.
- addBuilderPlatforms(bottom, top): platform every 5 levels, with a random side (floorside += 1..3, mod 4). Each level: makeBuilderPlatforms (a plate of accent blocks with a hole at z, ladders at x=1 on the next levels, one platform at the top of each 5 steps). Odd levels: a tower device block (meta 9) at a random spot; even levels: a lamp cluster (makeLampCluster). Two start platforms at x=1 and x=3, and four ladder posts below the bottom.
- addTopBuilderPlatform: the top plate of accent blocks, a ladder column, a tower device block (meta 6) and a lever (meta 5 or 6), and four fence posts above.
- makeBuilderPlatform(rotation, y, z, hole): accent blocks at x=1..2 for z-1..z+1 (z itself skipped when hole), a tower device block (meta 6) at x=2, and a lever (meta 5 or 6) above.
- makeLampCluster(sx, y, sz): five random walks of 10 steps each from (sx, y, sz), placing redstone lamp (off, meta 0) on each step, bounded by a radius of 4 around the start.
- The Main build for index 0 adds a ring of accent blocks at y=-1 (below the tower); the base is raised on this ring.

## Oddities and bugs (dark tower)

- Wing netherTransformBlob tests the same (+,+,+) point twice. Port: test each point once.
- Wing addHalfFloors starts rotation with `% 3` (not `% 4`). Port: keep the same result, or use the value as written.
- Wing addSmallTimberBeams sets platform meta to 3 after pillar meta (the platform meta line is repeated). Port: pick one.
- Wing makeNetherburst indexes the direction table with a single entry for x, y and z. Port: use real 3D offsets. It has no caller (see above).
- Main constructor sizes and the Main size of 19 are inferred from the size checks (getValidOpening uses size == 19). The super call was not read: unverified.
- Main addTopBuilderPlatform and makeBuilderPlatform place a tower device block with different metas (6 and 9); both used in the source, keep as written.
- The earlier pass left many obfuscated block ids unnamed; the names here are the resolved ones. Still **unverified**: the torch slot of the reappearing-maze dead end, and the lever-like piece of the lounge block (meta 9).
- Chest tables: dark tower cache (rooms), dark tower key (key towers), basement (botanical). The item lists are inside the loot table classes, not in this part: **unverified**.
- Spawners: Tower Golem, Redscale Broodling, Blaze, Mini Ghast. Spawn lists per level: **unverified** (not in this part).
- The mini ghast spawner settings (SpawnRange 16, SpawnCount 1) are the only spawner tags written here.

## Unverified (summary)

- Boss-trap full-floor call argument 3, and the full-floor accent flag.
- Wing door method details (VANISHING behaviour).
- Lounge lever-like piece, reappearing-maze dead-end torch slot, tree generator types 0-2.
- Dark tower loot contents and spawn lists per level.
