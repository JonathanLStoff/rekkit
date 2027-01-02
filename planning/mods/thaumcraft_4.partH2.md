# Thaumcraft 4.2.3.5 outline, part H2: The Outer Lands

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5`. Behaviour written in our own words.

## 2. The maze (MazeGenerator, MazeHandler, MazeThread, Cell, CellLoc)

### 2.1 Storage of cells
- A cell is one 16-bit value. Bits 0 to 3 are the four walls-open flags: bit 0 north, bit 1 south, bit 2 east, bit 3 west. Bit 4 is "above" and bit 5 is "below" (unused by the generator, set only by the carving pass for junction marks). The high byte (bits 8 to 15) is the feature id (signed byte, read as `data >> 8`).
- Cell packing: `Cell.pack()` ORs the flags back and writes the feature into the high byte. Unpacking reads the same bits back.
- The labyrinth is one global concurrent map from `CellLoc` (x, z) of the maze-cell grid to that packed short. Value 0 means "empty but reserved". Only values greater than 0 are written to disk.
- `CellLoc` hashes as `x + z << 8` (note: the shift binds after the addition, so the hash is `x + (z << 8)`). Equality is on x and z. Ordering is by z, then x.
- Save: a compound tag with list `cells`; each entry has int `x`, int `z`, short `cell`. Only entries with cell > 0 are written. Written to `labyrinth.dat_new`, then the old `labyrinth.dat` is moved to `labyrinth.dat_old`, then the new file takes `labyrinth.dat`. The save wraps the data under a root compound key `Data`.
- Load: read `labyrinth.dat`; if it fails or is missing, read `labyrinth.dat_old`. Load clears the map first. Read errors are printed and ignored (the map stays empty).
- Save and load are both in the world save folder (the dimension's save directory, not a per-chunk file).

### 2.2 Placement and distance
- `MazeHandler.mazesInRange(chunkX, chunkZ, w, h)` returns true if any stored cell lies within a box of cell-offsets from -w to +w on x and -h to +h on z around the point. Used as the "too close to another maze" test by the caller (caller not read in this part; unverified which w and h it passes).
- `MazeThread(x, z, w, h, seed)` builds one maze. It first reserves five cells with value 0: the centre (x, z) and the four corners at (x plus or minus w, z plus or minus h). These are the four corner anchors plus the centre.
- It then generates a grid of size w by h, retrying with seed + 1 until the generator returns true. Maze width and height are passed in; the generator asserts nothing about range, so the caller picks them (unverified: the caller's size range).
- The grid is copied into the map with offset: column origin `x - (1 + w/2)` and row origin `z - (1 + h/2)`. Only cells with value greater than 0 are copied.
- Afterwards, each of the five reserved cells that is still 0 is removed from the map. So the anchors survive only where the maze wrote them.

### 2.3 Generator algorithm (MazeGenerator.generate)
Grid is `int[height][width]`, all zero at start. Constants: N=1, S=2, E=4, W=8, and A=16, B=32 for the two special markers.
1. Pick one of four corners at random (0,0), (w-2,h-2), (w-2,0), (0,h-2) as the "base". It writes a 2x2 block of fixed values 512, 768, 1024, 1280 (a four-part feature stamp) at the base.
2. Centre cell is set to value 256 (the start cell). Start is at (1 + w/2, 1 + h/2).
3. Scatter pass: `(w+h)/4` loops, each picks a random square of side 1 to 3 and marks each zero cell in it as -1 (a "room blob"). A side of 3 decrements the loop count, so larger blobs are rarer. Later, -1 cells are reset to 0.
4. Pick a random first direction for the start, connect start to its neighbour, and push the neighbour as the first frontier cell.
5. Randomised depth-first carving over the frontier. The next frontier index is taken with a biased draw: 45% of the time the newest cell (last in list), 45% a uniform random cell, 10% the oldest cell. Each step shuffles the four directions and carves to the first neighbour still at 0 that is strictly inside the border (not on the outer ring). A cell with no free neighbour is removed from the frontier. The pass ends when the frontier is empty; if nothing was ever carved it returns false.
6. Random extra openings: from the start, each direction to an interior cell that is non-zero has a 50% chance to open a second connection (loops in the maze).
7. Base connection: try to join the base 2x2 block to any non-feature neighbour. If that fails, a second carving pass from the base's free neighbours runs and fills 25344 (a fixed mask bit set, marks the cell as "fused") in the cells it creates. Failure of that pass makes the whole generate return false, so the caller retries with the next seed.
8. Clean-up: cells with feature 99 are reset to feature 0.
9. Dead ends: every cell with exactly one open wall and feature 0 is a dead end. If there are none, generate returns false.
10. One random dead end becomes feature 6 (the key room). Then up to half of the remaining dead ends (integer division of count by 2) become feature 7, 8 or 9 chosen uniformly (7 + rand 0..2). Feature 7 is the nest, 8 the library room, 9 a plain passage variant (see section 3).
11. Scatter features: every feature-0 cell with at least one open wall has a 1 in 25 chance to receive a feature. The pick is uniform over 8 buckets: bucket 0 gives 8, 1 gives 10, 2 or 3 gives 11, 4 or 5 gives 12, 6 gives 13, 7 gives 14. So ids 11 and 12 are each 1/4 of the scatter picks, ids 8, 10, 13, 14 are 1/8 each. Scatter cells are about 1/25 of open feature-0 cells.
12. Returns true.

### 2.4 Feature ids (as read by MazeHandler.generateEldritch)
| id | room builder |
|---|---|
| 1 | GenPortal (portal room, the entry point) |
| 2, 3, 4, 5 | GenBossRoom (boss room, four variants) |
| 6 | GenKeyRoom (locked key room, one per maze) |
| 7 | GenNestRoom |
| 8 | GenLibraryRoom |
| 9 and up, plus default | GenPassage (default passage) |
Passage choice: only one passage variant exists (the random pick is over 1 value), so every passage cell uses GenPassage.generateDefaultPassage.
After any room, the common decoration pass GenCommon.processDecorations runs.

### 2.5 Special cells and their share (summary)
- Start cell and base 2x2: the portal room area (id 1) is the start.
- One key room (id 6) per maze, at a random dead end.
- Up to half the remaining dead ends: ids 7, 8 or 9 each about a third of them.
- Interior open cells: 1 in 25 gets an extra feature (ids 8 to 14 as above).
- Boss rooms (2 to 5) are not placed by the generator; they come from a caller (unverified).

### 2.6 Unverified and port notes
- Maze size range and spacing are set by the caller of MazeThread and mazesInRange (not in H2 scope); to be confirmed from ChunkProviderOuter.
- Port: keep the packed 16-bit cell format and the save key names (`cells`, `x`, `z`, `cell`) so existing worlds load. Keep `labyrinth.dat` with the `_new` and `_old` rotation. Note: the hash in CellLoc has a precedence quirk; a port may use any hash as long as lookup is consistent.

## 3a. Room builders: shared helpers (GenCommon)

### 3a.1 Geometry
- A maze cell is one chunk: origin `x = cx * 16`, `z = cz * 16`, height base `y` passed in (50 for all room builders in MazeHandler). A room covers 16 by 16 blocks on the top plane and the wall pattern runs over 11 by 11 blocks (offsets 0 to 10).
- `generateConnections(cell, depth, justTip)`: for each open side of the cell (north, south, east, west), it stamps the 11 by 11 connection pattern outward from the wall, `depth+1` layers deep (layer d is at distance d from the chunk edge). With `justTip` set only the last two layers are stamped, and only the inner 7 by 7 window of the pattern, skipping pattern value 8 in the final layer (so a tunnel mouth is open).
- Connection pattern (rows are height from top, columns are width; values are block codes below): a rounded tube, outer ring 1 (bedrock-type code), next ring 8 (void, nothing), then wall 2 (stone), inner area 9 (air), with 5, 6, 3, 4 at the four corners of the inner box (stairs), and 6 and 3 at the bottom corners. Zero corners at the outer four corners.

### 3a.2 Block codes used by the plan tokens
- 1: bedrock where the cell is air only.
- 2: stone wall. Cosmetic solid block meta 11. Each placed wall block has a 1 in 25 chance to become a decoration candidate, and some of those become crab-spawner candidates (see 3a.4).
- 3, 4: eldritch stair, facing one way (corner pieces). Each has a 1 in 200 chance to register a loot urn above its top.
- 5, 6: eldritch stair, other facing (corner pieces).
- 7: eldritch block meta 4.
- 8: eldritch nothing (the void block, see section 5).
- 9: air. Also removes the position from all decoration lists.
- 10, 11: eldritch stair turned by facing (for walkway steps).
- 15: eldritch block meta 7 (door piece), also cleared from decoration lists.
- 16: eldritch block meta 8 (lock piece), also cleared from decoration lists.
- 17: airy block (blockAiry) meta 12 (void door).
- 18: cosmetic solid meta 12. 19: cosmetic solid meta 13. 20: eldritch block meta 10 (trapped stone). Each of 18 to 20 is skipped when the spot is eldritch nothing.
- 21: skip (nothing placed).
- 99: bedrock.
- Any other code, or a code that falls through: generic filler. When the spot is not eldritch nothing: cosmetic solid meta 14; with 1 in 25 it is eldritch meta 4 instead; else with 1 in 25 a crab-spawner candidate is recorded (rules in 3a.4).
- Placement flag: blocks other than eldritch nothing, bedrock and air are placed with the block-update flag 3; those three use 0.

### 3a.3 Obelisk column
- `genObelisk(x, y, z)`: eldritch block meta 1 at y, then meta 2 at y+1 through y+4 (a five-high column). Used at the entry area (see H2 section 1 when written).

### 3a.4 Decoration pass (processDecorations, runs once after every room)
- Urns: for each urn candidate with air above, the block below becomes cosmetic solid meta 15 and the block above is a loot urn. Urn meta: 2 with 2.5% chance, 1 with 7.5% (up to 10% total), else 0.
- Common decorations: a candidate is kept only if it has exposed sides, either exactly one or the bedrock-showing test fails, and no eldritch block is adjacent. Meta is 4 (2 in 3), else 5 (2 in 8 of the rest), else 10. A meta 4 decoration, with 1 in 12 chance, also places an eldritch crystal (crystal meta 7, orientation set from direction) on the first free side.
- Crab spawner candidates: a candidate with exactly one exposed side and no eldritch block adjacent becomes eldritch meta 9, with the tile's facing set to the first free side.
- Lists are cleared after each pass.

### 3a.5 Unverified
- The exact crab-candidate rule in 3a.2 (for feature 7 nests, always a crab; for feature 12 half of the time; otherwise 1 in 25 for other cells) is as read; confirm against the nest builder in 3b.

## 3b. Room builders: portal, key, boss doorway

### 3b.1 Portal room (GenPortal, feature 1, the entry room)
Origin chunk at height base 50. Layers from the floor (offsets are block heights above base y):
- Floor: y-1 bedrock (1) over the 13 by 13 interior (offsets 2 to 14); y is void (8); y+1 is eldritch-stone no-spawn (19).
- Ceiling: y+13 bedrock, y+12 void, y+11 stone (2) over the same footprint.
- Outer shell: the 15 by 15 ring of 1 (bedrock) over heights 0 to 12, the inner ring of 8 (void) over heights 1 to 11 but skipped on the side that has no open maze wall for heights below 10. Walls on sides with an open connection are void only above height 10, so the entry opens to the adjoining passage.
- Interior ring of stone (2) on heights 2 to 10 with the same skipping rule; inside it a diamond of no-spawn (19) that rises from the floor toward the centre column.
- Stairs (code 10, facing outward) at height 2 on the four 5-block edges, 5 blocks long per side.
- Four corner pillars (x 4 to 5 and 11 to 12) at heights 3 to 8: stairs (10) at height 3 and stairs (11) under the upper ledge at height 8.
- Connections: generateConnections with depth 3 and justThetip set on all open sides.
- Inside the four corner areas (3 to 4 blocks in), the air is cleared (9 plus air set) for heights 1 to 11.
- Centre: eldritch block meta 3 at height 2 (the base of the portal), then the eldritch portal block at height 3, then the obelisk (see 3a.3) from height 4 upward.

### 3b.2 Key room (GenKeyRoom, feature 6)
- Same shell as the portal room (floor and ceiling bedrock and void, shell of stone, stairs at height 2).
- Walls are a cage: the ring at offsets 3 and 13 is filled with eldritch-stone no-spawn (19) where the pattern is a cross, otherwise cosmetic solid meta 12 (18). A 3-wide cross at x and z equal 7, 8, 9 heights 4 to 8 is no-spawn, with the centre column hollow at height 6.
- Centre: eldritch block meta 3 at height 2, then the key item at the centre: a permanent floating item entity of the eldritch-object item, damage/meta 2 (the runed tablet key, see section 4), at (8.5, 3.5, 8.5), zero velocity.
- Guardians: count = 2 on Peaceful or Easy, 3 on Normal, 4 on Hard. Each spawns at height 2, at a random offset of 1 to 3 blocks from the centre with a random sign per axis. Leash radius 16 from the centre. If the count is 4 or more, the first guardian is made a champion (`makeChampion`).

### 3b.3 Boss doorway (GenBossRoom, features 2 to 5)
- The boss room body is a 7 by 7 doorway pattern set on the wall of each open side (offset 3 on north and west, 13 on south and east; the doorway runs across 5 to 11 on the other axis). Heights 2 to 8.
- Pattern: outer ring (2) is cosmetic stone meta 15 (code 2); the 5 by 5 interior is air-type void door (code 9 = void door, meta 17 "airy" block); the centre of the pattern is the lock (code 1 = eldritch block meta 8 via code 16). The lock tile gets its facing set to the wall direction.
- Feature 2 to 5 also call one of four quadrant builders (Gen2x2 upper-left, upper-right, lower-left, lower-right) before the doorway stamp. See section 3c.

## 3c. Room builders: nest and library

### 3c.1 Nest room (GenNestRoom, feature 7)
- Outer shell: bedrock ring (1) on heights 0 to 12 over the 15 by 15 ring, the void-wall ring (8) on heights 1 to 9 with the same open-side skipping as 3b.1, and a random mix of void and bedrock on the top layers (heights 8 to 10). The exact first loop block (floor code) is unverified: the first 19 source lines were not read in this part.
- Walls: between offsets 3 and 13, heights 2 to 8, every ring cell is unclean stone code 21 (CRUST). Inside, on the four sides, 21 is placed only where it touches an open maze side, with a 50 percent roll.
- Floor pattern at heights 8 to 11: a ceiling of crust (21) on the 2 to 14 ring at height 9, void (8) at height 10 and bedrock at height 11.
- Hanging crust: at each ring cell at height 8 either crust (50 percent) or, failing that and 50 percent more, a crystal (crystal meta 7, orientation down) where the cell is air.
- Central column (x 8, z 8): crust from heights 2 to 4 with random crust arms (each 50 percent) at height 3; a single crystal-type eldritch block meta 7 at height 5 (50 percent); crust column at heights 6 to 8 with random arms at height 7.
- Connections: generateConnections with depth 3, justThetip set.
- Loot scatter: a 11 by 11 area centred on the middle of the room. Each cell at height 2 has a 15 percent chance of a loot container: 20 percent loot crate (`blockLootCrate`) and the rest loot urn (`blockLootUrn`). Meta is 2 with 15 percent, 1 with a further 25 percent (of all rolls), else 0.

### 3c.2 Library room (GenLibraryRoom, feature 8)
- Shell: bedrock floor (y-1) and ceiling (y+12); void at y and y+11; stone (2) rings at y+1 and y+10 on the 13 by 13 interior, plus a stone outer wall on heights 2 to 10 with the open-side skipping rule.
- Interior frame: stone (2) on the 9 by 9 ring at heights 2 and 9 in the four corner 3 by 3 blocks.
- Eight bookshelf-like pillars: at heights 3 to 8 the corner cells (5,5), (5,11), (11,5), (11,11) hold cosmetic solid meta 15 at heights 3 and 8.
- Stairs (code 10 and 11) line the four sides: 5 in each side, at height 2 (facing in, code 10) and at height 9 (facing out, code 11).
- Pillars: eldritch block meta 5 at heights 4 and 7 with a slab of stone (`blockSlabStone`) meta 1 at height 5 and meta 9 at height 6 on each corner, the same at (8,8).
- Centre altar: cosmetic solid meta 15 at height 2, eldritch meta 5 at height 3, stone slab meta 1 at height 4 (mirror set at height 7 to 9).
- Connections: generateConnections, depth 3, justThetip set.

## 3d. Room builders: boss quadrants and passage (pending)
- GenPassage (278 lines) and Gen2x2 (239 lines) are still to read. Until then, the default passage and the four boss quadrants are unverified.

## 4. Locks and boss doorway data

### 4.1 MapBossData
- A saved-data record with one int `bossCount`, stored under the tag key `bossCount`. It counts how many bosses have been spawned in this world; it is read on load and written on save. Nothing else is in it.

### 4.2 Lock (TileEldritchLock, block meta 8, placed in the boss doorway)
- State: `count` (int, starts at -1 = locked), `facing` (byte, the wall direction the lock faces). NBT: `count` (short) and `facing` (byte).
- Unlock: right-click with the runed tablet key (eldritch object meta 2) held in the main hand. Only a lock with count below 0 accepts it: count becomes 0, the key is used up, sound `thaumcraft:runicShieldCharge`. Nothing else unlocks it.
- Running: each tick while count is not -1, count goes up. Every 5 ticks a sound `thaumcraft:pump`. When count passes 100 the boss spawns (once; the lock and the nearby void-door blocks are then removed).
- Boss choice: MapBossData field `bossCount` (world-saved under id `BossMapData`) is incremented by 1 per spawn, plus an extra 1 with 25 percent chance. The boss is `bossCount mod 4`: 0 golem room, 1 warden room, 2 cultist (crimson) room, 3 taint room.
- Arena search: scans the 5 by 5 chunk area around the lock. The centre is the chunk marked feature 2 (boss centre). Exit side is the last boss-room feature (2 to 5) with an open maze side. Boss room origin is the centre chunk plus 16 blocks, at height 50. Exit quadrant offset is plus or minus 8 blocks on x and z.
- Warden room: two obelisks, two eldritch-cap blocks (meta 3), four loot urns on the diagonals (each 90 percent), four corner eldritch meta 10 traps at height 3, four cosmetic solid meta 15 at height 2, a 3 by 3 floor pattern of stairs (ped values 2, -1, 1, 3) with crust meta 4 for the middle, then an Eldritch Warden boss placed at the exit side facing the lock. Sends each player within 300 squared distance the message key `tc.boss.warden`.
- Golem room: three obelisks, the same 3 by 3 floor pattern, crust (no-spawn) loot scatter with 15 percent chance on diagonal ring cells (crate 30 percent, else urn; urn meta 2 with 5 percent, 1 with 15 percent more), then an Eldritch Golem boss at the room centre. Message `tc.boss.golem`.
- Cultist room: a 9 by 9 crust-type floor with randomised holes, a 5 by 5 frame of tile blocks with random fill, then a cultist portal entity (EntityCultistPortal) at the centre at height 2. Message `tc.boss.crimson`.
- Taint room: sets the biome to the taint biome over a 25 by 25 area, fills air above with taint fibres (random meta 1 at 1 in 4), random taint blocks at heights 2 and 3, and random taint at height 1. Spawns 5 taint boss entities: a first champion (taintacle, or giant on Hard), then four more alternating between taintacle and giant, each made a champion. Message `tc.boss.taint`.
- Each boss spawn also removes all void-door (airy) blocks within 2 blocks of the lock, sending a sparkle packet of colour 4194368 to the area.

## 1. Way in

### 1.1 Eldritch altar (meta 0) and eyes
- Four eldritch eye items (eldritch object, meta 0) open the way. Right-click with one eye in hand (not sneaking) adds one eye to the altar, eye count up to 4; each eye is used up.
- On every eye added, the altar calls checkForMaze: it picks a width and a height, each 15 + 2 * (0 to 7) (so 15, 17 ... 29 cells on each side). If no existing maze lies within that many chunks of the altar (in each axis), it starts a MazeThread in a new Java thread with a random seed. If a maze is in range, nothing is generated.
- The third eye (added when two are already placed) turns on the spawner flag with spawn type 1. While spawner is on, after counter 80 and every 40 ticks, the altar tries to spawn one Eldritch Guardian within 4 to 10 blocks horizontally and 0 to 3 blocks vertically (must be on a solid block, empty space, not in light, and of the mob type's spawn rule).
- Spawn type 0 (cultists): the altar spawns four Cultist Clerics at its corners (plus or minus 2 blocks), marked as ritualists; if more than 2 succeed, the flag spawnedClerics is set. After that it spawns Cultist Knights (up to 8 cultists within 24 by 16 by 24) at the same 4 to 10 blocks offsets, and stops (flag cleared) when no cleric is left in range. Nothing in the right-click path sets type 0 (unverified whether another caller does).
- Altar NBT: `eyes` (byte), `open` (bool), `spawnedClerics` (bool), `spawner` (bool), `spawntype` (byte).

### 1.2 Obelisk (meta 1 tile, shaft meta 2)
- Five-high column (from genObelisk: meta 1 at the base, meta 2 above it up to height 4).
- Every 20 ticks on the server it finds every living Eldritch mob (IEldritchMob) within 6 blocks and gives it two 2-second effects (level 1). Those mobs already immune to the second effect are skipped. The first effect's identity is unverified (Potion field name not confirmed).
- Client: a wisp particle from the obelisk to each such mob every tick, at a random height from 1 to 4 blocks above the base.

### 1.3 Cap (meta 3)
- A tile entity with no ticking, used as the top block of obelisks and as the decorative cap in the boss rooms. Render distance 9216.

### 1.4 Portal (BlockEldritchPortal, the portal block; TileEldritchPortal)
- Placed at the centre of the portal room (3b.1) above the eldritch base and below the obelisk. Solid: no. Collision: none. Selection: none. Hardness -1 (unbreakable), blast resistance 200000, light 15, no drops, not replaceable, opaque: no. Metadata unused.
- Support rule: on any neighbour update, if the block above or below is not eldritch block (any meta), the portal removes itself.
- Tile: `opencount` (client only, goes 0 to 30 for the opening animation), `count` (every tick).
- Every 5 ticks on the server: each player standing in the 1 by 1 by 1 cell (widened by 0.5 horizontally and 1 up) who is not riding anything and not carrying a riding passenger is handled:
  - If their cooldown is above 0, it is reset to 100 (no travel).
  - If they are in the Outer Lands, they go to the overworld (dimension 0) through the thaumcraft teleporter, cooldown set to 100.
  - Otherwise they go to the Outer Lands (dimension id Config.dimensionOuterId) through the same teleporter, cooldown 100. If the research "ENTEROUTER" is not complete for them, it is completed and the client is sent the completion packet.
- Client sound `thaumcraft:evilportal` at volume 1.0 every 250 ticks (and at tick 0).
- Landing spot: decided by TeleporterThaumcraft (not read in this part, unverified). Expect the player to land near the portal room, not inside a maze cell.
- The cost to open is the four eyes; going back through the portal costs nothing.

## 1.5 Way-in summary
- Open: 4 eldritch eyes at an altar (sets the maze). Enter: walk into the portal block in the centre of the portal room (cells with feature 1). Leave: walk into the same block in the Outer Lands. Cultists: the altar only spawns them under spawn type 0, which the right-click path does not set.

### 4.3 Still unread
- The key room's item object is an eldritch object meta 2 (see 3b.2). Confirmed in the code: the lock block itself is removed at spawn time (not kept after the boss). Remaining unverified: the cultist portal entity behaviour and the taint biome helper.

## 5. Eldritch blocks (BlockEldritch, all metadata; BlockEldritchNothing)

### 5.1 BlockEldritch (one block id, metadata selects the piece)
Common properties: rock material, hardness 50, blast resistance 20000, stone sound, opaque: no, full cube bounds, no creature spawning, creative tab Thaumcraft, creative list shows only meta 4. Renderer is a custom eldritch renderer. Light default 8 unless listed.

| meta | piece | tile entity | light | hardness | blast res. | drop when broken |
|---|---|---|---|---|---|---|
| 0 | eldritch altar | TileEldritchAltar | 8 | 50 | 20000 | nothing (only meta 4 and 5 drop) |
| 1 | obelisk | TileEldritchObelisk | 8 | 50 | 20000 | nothing |
| 2 | obelisk shaft | none | 8 | 50 | 20000 | nothing |
| 3 | cap | TileEldritchCap | 8 | 50 | 20000 | nothing |
| 4 | crust (decorative block, wall decor) | none | 12 | 2.0 | 30 | the block itself (meta 4) |
| 5 | crust, heavy | none | 12 | 2.0 | 30 | eldritch resource item meta 9; also 1 to 4 XP |
| 6 | crust, very hard | none | 5 | 4.0 | 100 | nothing |
| 7 | crystal-type crust, unbreakable | none | 12 | -1 (unbreakable) | max (unbreakable by blasts) | nothing |
| 8 | runed lock | TileEldritchLock | 5 | -1 (unbreakable) | max | nothing |
| 9 | crab spawner | TileEldritchCrabSpawner | 4 | 15 | 30 | nothing; XP 6 to 10 |
| 10 | trap stone | TileEldritchTrap | 0 | 15 | 30 | nothing; XP 1 to 4 |

- Dropped item meta: a block of meta 2 drops as item meta 1 (the obelisk piece); every other meta drops its own meta.
- Breaking any piece with meta 0 to 3 (altar, obelisk, shaft, cap) on the server removes every block of this id with meta under 4 inside a box of 7 by 5 by 7 around the break point, then a power-1 explosion without fire at the centre. Pieces with meta 4 and up do nothing extra.
- Textures by meta (sides): meta 4 uses texture es_i_1, 5 es_i_2, 6 deco_1, 7 deco_3, 8 deco_2 (on the facing side only, else deco_3), 9 is the cosmetic solid meta 14 texture, 10 picks one of four stone runes by position. Top/bottom base texture is obsidian tile.
- Texture set rule for the port: each meta needs its own face sprite, not one texture on every side.

#### 5.1.1 Altar (meta 0) interaction
- Right-clicking the altar (not sneaking, holding the eldritch object item of meta 0 = eye) adds an eye, up to 4. Each eye consumes one item from the hand.
- Adding the third eye (when eyes are already 2 or more) sets the spawner flag true and spawn type 1 (cultist spawn mode).
- After each eye: the altar re-runs its maze check, marks the tile dirty, re-syncs the block, and plays sound `thaumcraft:crystal` at volume 0.2, pitch 1.0.
- Stored state: eyes count (byte).

#### 5.1.2 Lock (meta 8) interaction
- Holding the eldritch object of meta 2 (the key tablet, section 4) while right-clicking a lock whose counter is below 0 sets the counter to 0, consumes one key, syncs the block and plays `thaumcraft:runicShieldCharge` at volume 1.0.
- A lock with counter 0 or more is not changed by a key. Particles: a spark effect while the counter is 0 or more (client), none when below 0.

#### 5.1.3 Trap stone (meta 10) and rune particles
- Client random tick: 16 to 19 rune particles at random points near the block, colour blue-violet (red 0.5 to 1.0 random, green up to 0.3, blue 0.9 to 1.0), only into empty air.

#### 5.1.4 Explosion and hardness summary for the port
- Hardness by meta: 4 and 5 have 2.0 (fast), 6 has 4.0, 7 and 8 are unbreakable by hand (-1), 9 and 10 have 15.0, the rest use the base hardness 50.
- Blast resistance: 4, 5, 9, 10 have 30; 6 has 100; 7 and 8 have an unlimited value; the rest use the base 20000.
- Light: 4, 5, 7 give 12; 6 and 8 give 5; 9 gives 4; 10 gives 0; all others give 8.
- Creature spawn: none on any piece.
- Block shape: full cube for collisions and selection (all pieces).

### 5.2 BlockEldritchNothing (the void block, code 8 in the plan)
- Block with no render (no model), not opaque, no pick block, drops nothing (no item).
- Hardness 6000000 (unbreakable), blast resistance 6000000, light 3 (0.2 of 15). Sound: the cloth-type set (unverified).
- Collision box: empty (you walk through it). Selection box inset by 1/8 on all sides.
- Entity contact: any non-creative player or entity that has existed more than 20 ticks takes 8 damage from a void damage source each tick it stands inside. Creative-mode players are immune.
- Neighbour update: when a neighbour changes, the block sets its metadata to 1 if it is exposed to air (BlockUtils.isBlockExposed) or 0 if not. Meta 1 is the only meta with a tile entity (TileEldritchNothing, carries no data).

### 5.3 Oddities and port notes
- Only the altar's drop list is empty; the obelisk and the other meta 0 to 3 pieces drop nothing when broken. Recommend the port keep this, since the pieces are structural.
- The explosion on break of pieces 0 to 3 can destroy the altar neighbour in the box; recommend the port keep the 7 by 5 by 7 box but with no fire.
- Blocks with hardness -1 (7 and 8) are unbreakable by hand; the lock stays until a key resets it, so a port must not let the lock be dug out.
- The random-tick sound and particle behaviour (5.1.2 and 5.1.3) is client only.
- Unverified: the exact sound set of BlockEldritchNothing and the name of the void damage source.

## 5b. Loot containers and crab spawner

### 5b.1 BlockLoot (two blocks: loot crate and loot urn; item form BlockLootItem)
- One Block class, two instances chosen by render type: urn (render type 1) and crate (render type 0). Icons: top, and three side sprites by meta (`_side_0` to `_side_2`), prefix `urn` or the crate prefix.
- Hardness 0.15, blast resistance 0, creative tab Thaumcraft. Not opaque. Full-cube bounds overridden per type: urn is a small 12/16 by 12/16 column (height 0.8); crate is the 14/16 inset box (1/16 inset, height 14/16).
- Creative list: meta 0, 1, 2 (three variants).
- Meta 0, 1, 2 are loot tiers. On break, the number of rolls is 1 + meta + random 0 to 2, and each roll is one loot stack from the shared loot generator at that tier (a stack may be empty and is skipped).
- Pick: meta equals item meta (no mapping).

### 5b.2 Crab spawner (TileEldritchCrabSpawner, block meta 9)
- Stored: `count` (int, starts at 150, not saved), `facing` (byte, NBT `facing`), `ticks` (random start under 500).
- Ticks on the server: `count` goes down by 1 each tick. When it is below 0 it resets to 50 to 99. At count 15, if a player is within 16 blocks and the crab count within 32 blocks is 5 or fewer, it plays the block event (noise) and the sound `random.fizz` at volume 0.5. At count 0 or below, while a player is in range and the crab count is 5 or fewer: count resets to 150 to 249, one crab is spawned, sound `thaumcraft:gore` at volume 0.5.
- Crab spawn: one Eldritch Crab at the block next to the facing side, velocity 0.2 along the facing direction, helmet off.
- Venting: a received block event of type 1 sets venting to 20 ticks. While venting, 3 vent particles per tick; otherwise 1 in 20 chance per tick to draw one vent particle. Vent colour 10061994, size 2.0. Vent particles leave from the facing side.
- Facing: the spawner's facing is set by the decoration pass (first free neighbour side, 3a.4).
- Render bounds: plus or minus 1 block.
- Hardness 15, blast resistance 30 (from BlockEldritch, section 5.1).

## 6. WorldProviderOuter (the dimension)
- Name shown: "The Outer Lands". Welcome message "Entering The Outer Lands". Depart message "Leaving The Outer Lands".
- Biome: a single fixed biome, `ThaumcraftWorldGenerator.biomeEldritchLands`, used for every column (a single-biome provider).
- Dimension id comes from the Thaumcraft config value `dimensionOuterId`. The provider marks itself as having no sky-based day cycle for the ground (see below).
- Chunk provider: ChunkProviderOuter, built with the world seed and the generate-structures flag true.
- Light: the provider has no sun-light-based sky curve and reports no light-brightness boost.
- Celestial angle: constant 0 (time does not advance in the sky; fixed-time sky).
- Sky colour: a fixed colour value 10518688 (a dim blue-grey), multiplied by 0.15 at all times (so very dark). Sunrise/sunset colour: none.
- Fog: none set here (the client sky/fog path returns null, so vanilla fog colour is used). Star brightness: 0.
- Clouds: disabled (the cloud-height check returns false). Sky rendering: disabled (returns false). Void-of-sky: "does not have a sky" flag is set to true (the field set in the setup method).
- Respawn: no fixed spawn point (the spawn-point method returns null). The average ground level is 50.
- Weather: no rain or snow (snow-at-position returns false, rain/snow ice returns false, lightning returns false). Blocks do not freeze (freeze check returns false).
- Map: the minimap spins (returns true).
- Build rules: the "can respawn here" and "can build" check returns true for the client-side check at the given coordinates (only one method is set, unverified for the server side).
- Sun brightness factor: 1.0 on the client (constant).
- Height limit: the vanilla 256 is not changed here (unverified).

Unclear: exact server-side build restriction and respawn rule (the caller for the portal logic is not yet read).
