# Twilight Forust outline, part H: Labyrinth (minotaur maze), hill maze, stronghold, biome check

Source: `assets/decompiled/TwilightForest/twilightforest/structures/` (ComponentTF*, StructureTF*, TFMaze), `twilightforest/world/MapGenTFStronghold`, the TF biome classes (Snow, Clearing, Base), `TFFeature`, `TFTreasure`. Every number below was read in the source unless marked **unverified**.

## Naming

- Block names are the plain vanilla 1.4.7 names from `target/fleet/slices/names-147.md` (block table, class prefix amq). Ids past the block table use the vanilla order and are marked **inferred**.
- Twilight blocks use the names from `planning/mods/twilight_forest.partA.md` and `partA2.md`: **mazestone** (metas 0-7, eight variants), **tower wood**, **tower device**, **boss spawner** (meta 0 naga, 1 lich, 2 hydra), **TF plant**, **TF log**.
- Mazestone meta names are not read: **unverified** (read `block/BlockTFMazestone` if needed). Meta numbers are given raw.
- The maze grid algorithm (carve rooms, recursive backtracker, four exits, copy to structure) is the TF maze helper; named here, not outlined.
- Treasure tables are named in words with the TFTreasure field in brackets.

## 1. Labyrinth (major feature "labyrinth", TFFeature id 13, decorations on, structure on)

Entry: the major-feature start makes its first piece `ComponentTFMazeRuins` at the chunk centre, y = sea level + 1.

### 1a. ComponentTFMazeRuins (the anchor)
- Zero-size box at the anchor. Adds three children at once:
  - Minotaur maze, level 1, at (x, y-14, z).
  - Entrance shaft at (x+1, y, z+1).
  - Mound at (x-14, y, z-14).

### 1b. ComponentTFMazeMound (hill over the labyrinth)
- Box 35 x 9 x 35 (local x 0..34, y 0..8, z 0..34), random rotation.
- Placement: average ground level over the footprint. Each column contributes max(surface height, sea level), counted only where the box contains y = 64. If no column qualifies, the build is skipped and retried on a later call. Then the box is moved so its bottom is at **average ground - 1** (box top = average ground + 7).
- Shape, per column (x, z in 0..34; cx = x-17, cz = z-17; d = int(sqrt(cx² + cz²)); h = int(cos(d/35 · π) · 11)):
  - The 4x4 core (cx and cz both in -1..2) is skipped.
  - A column is kept when it is in the corner region (cx outside -1..2 AND cz outside -1..2), or when h > 6.
  - **Grass block** on the kept column at height h (cells above local y 8 are clipped by the box).
  - **Dirt**:
    - Corner region (both outside -1..2): dirt in the column from y = h-1 downward (the fill goes down to the box floor; the exact lower bound of this helper is **unverified**).
    - Cross band (exactly one of cx, cz in -1..2, and h > 6): dirt from y = 6 to y = h-1.
- Child: upper entrance at local (10, 1, 10) relative to the mound's own corner (before the offset shift).

### 1c. ComponentTFMazeUpperEntrance (the surface building, 16 x 5 x 16)
- Walls: mazestone outline. Layers: y0 meta 6 full ring; y1 meta 3 ring; y2..y3 meta 1 ring; y4 meta 3 ring. Interior 1..14 x 1..4 x 1..14 is air.
- Four doorways, one per side (x = 0 and 15, z = 0 and 15): a fence frame (fence) with a 2 x 3 air hole in the middle (x 6..9 or 7..8 band).
- Roof-level chance 0.2 of gravel scattered over the box (what the 0.2 roll controls: **unverified**).
- Central 6 x 6 pillar: mazestone meta 3 ring at y1 and y4 (x and z 5..10). Inside 5..10 x 2..3 x 5..10, iron bars with a 0.7 chance per block. The floor hole 6..9 x 0 x 6..9 is air and opens a shaft to the maze below.

### 1d. ComponentTFMazeEntranceShaft (the shaft down)
- 6 x 15 x 6 column; walls mazestone meta 1, interior 4 x 4 air. Runs from ground minus 10 to ground plus 4 (cut to average ground minus 12 base). No children.

### 1e. ComponentTFMinotaurMaze (the labyrinth itself)
- Maze size 22 cells, diameter 110 blocks (cell = 5 blocks), radius 55, box y 0..5 (6 tall). Random rotation fixed to 0 for the box.
- Grid seed = a mix of the box corner coordinates.
- Rooms: 7 rooms. Room 0 is the entrance cell (default cell (11,11) for level 1, or the parent's exit cell for level 2). Rooms 1..6 go to random cells not within range of earlier rooms: range 7 for room 1, range 4 for the rest.
- Maze walls: floor layer y0 mazestone meta 6; roof y5 mazestone meta 0 on level 1 (level 2 has no roof stone). Maze wall mazestone meta 1; wall variant mazestone meta 4 at chance 0.2; pillar mazestone meta 2; root and head mazestone meta 3; torch rarity 0.05, tall 2, head 1, roots 1, odd bias 4. Which flag picks the roof stone variant: **unverified**.
- Level 2 (when level == 2) first fills a bedrock slab over the whole area from y -1 to y 6, then carves the maze out of it. The maze is 2 blocks higher (copied at y+2).

Room type per room index (`makeRoom`):

| index | level 1 | level 2 |
|---|---|---|
| 0 | plain room | plain room |
| 1 | exit room | boss room |
| 2, 3 | collapse room | mushroom room |
| 4 | fountain room | vault room |
| 5, 6 | spawner-chest room | spawner-chest room |

- Level 1 spawns the level-2 maze after its own children: centre (x, z) of its box, y minus 10, entrance = the room-1 cell (exit room) of level 1.

Corridors and dead ends (`decorateDeadEndsCorridors`): scan every maze cell.
- A cell open on exactly one side is a dead end. Its rotation is the open side. Type = a random integer 0..7:

| roll | type (level 1) | type (level 2) |
|---|---|---|
| 0 and any other roll | plain dead end | plain dead end |
| 1 | dead end chest | dead end chest |
| 2 | dead end trapped chest | dead end trapped chest |
| 3 | dead end torches | dead end torches |
| 4 | dead end fountain (water) | dead end fountain (water) |
| 5 | dead end lava fountain | dead end lava fountain |
| 6 | dead end painting | dead end painting |
| 7 | dead end roots | dead end shrooms |

- A straight corridor cell (two walls on one axis, open on the other, diagonal neighbours walled) is a corridor. Type = random integer 0..4: 0 nothing, 1 plain corridor, 2 iron-bar corridor, 3 nothing, 4 roots (level 1) or shrooms (level 2).
- A corridor or dead end is a 5 x 5 x 5 box at the cell origin + (1, 0, 1), rotated from the open side. Their decorations go into the same piece list.

Labyrinth mobs (feature table, `TFFeature.labyrinth`), weight, group min..max:
- Minotaur 20 (2..4) (group order **inferred**).
- Two unnamed monster classes 10 each (4..4); names **unverified**.
- Maze slime 10 (4..4).
- Unnamed monster class 1 (1..4) **unverified**.
- Fire beetle 10 (4..4), slime beetle 10 (4..4). The list continues past line 275 of TFFeature: **unread** (a pinch beetle may follow).

## 2. Rooms (each is 16 x 5 x 16 with a floor ring)

### 2a. Plain room (base)
- y0: ring mazestone meta 7 at 1..14; inner 2..13 mazestone meta 6.
- Each side open to the maze (the maze cell tells this) gets the fence doorway frame with a 2 x 3 air hole. Closed sides: nothing.
- Height 5 (y 0..4).

### 2b. Exit room (level 1, room 1)
- Base room plus a 6 x 5 x 6 stone column in the middle (x and z 5..10, y -5..0) of mazestone meta 1 (below ground). Rings at y1 and y4 of mazestone meta 3. A middle band y2..3 of iron bars. Interior 6..9 x -5..4 x 6..9 is air. This is the way down to the level-2 maze.

### 2c. Boss room (level 2, room 1)
- Does not call the base room build. Only the calls below are made.
- Doorways: for each side open to the maze, a solid fence wall across the opening (not an air hole): north z=0 and south z=15 at x 6..9, y 1..4; west x=0 and east x=15 at z 6..9, y 1..4.
- Floor, inner 1..13 in x and z: distance term dist = round(7 / distance from (x,z) to (7.5, 7.5)).
  - Mycelium at y0 when random(dist+1) > 0.
  - Mushroom at y1 when random(dist) > 0. Red or brown is a 50/50 roll (red mushroom or brown mushroom).
  - Near the centre dist is large, so mushrooms are common; at the edges dist is 1 and no mushroom is placed.
- **Corner pieces** (coordinates are inclusive boxes, x,y,z; "huge mushroom" = brown mushroom block (bq) or red mushroom block (br), meta 14 on every piece):
  - NW corner (treasure cell (3,2,3)): pad 1..3 x y1 x 1..3 red; walls x=1, z 1..4 at y2..3 and z=1, x 2..4 at y2..3 red; cap 1..3 x y4 x 1..3 red. Its treasure is at (3,2,3).
  - SE corner (treasure cell (12,2,12)): pad 12..14 x y1 x 12..14 red; walls x=14, z 11..14 and z=14, x 11..14 at y2..3 red; cap 12..14 x y4 x 12..14 red. (The pad and cap are red; the walls are red.)
  - SW corner (treasure cell (3,2,12)): pad 1..3 x y1 x 12..14 brown; walls x=1, z 11..14 and z=14, x 2..4 at y2..3 brown; cap 1..3 x y4 x 12..14 brown.
  - NE corner (treasure cell (12,2,3)): pad 12..14 x y1 x 1..3 brown; walls z=1, x 11..14 and x=14, z 2..4 at y2..3 brown; cap 12..14 x y4 x 1..3 brown.
  - Treasure: the labyrinth room table (TFTreasure field `labyrinth_room`) is placed at each of the **four** corner cells above. No chest block is placed in this room; the treasure helper decides the container (**unverified**: a chest block is a fix, see Oddities).
- Centre dais: brown mushroom block at 5..7 x y4..5 x 5..7; red mushroom block at 8..10 x y4..5 x 8..10.
- Boss: one minotaur-boss entity (EntityTFMinoshroom) at local (7, 1, 7), spawned once per room (flag taurPlaced), only if that cell is inside the bounding box.

### 2d. Collapse room (level 1, rooms 2 and 3)
- Base room, then per cell of the inner 13 x 13: dist = round(7 / distance to centre).
  - If random(dist) > 0: gravel column from y1 up to a random height (1..dist), then a 5-tall air cap (collapsed ground).
  - Else if random(dist) > 0 (second roll): dirt column from y5 up to 5 + root length, with a TF plant (meta 14) on top, length 0..4.
  - Else if random(dist+1) > 0: one gravel block at y5.
- No treasure, no spawner.

### 2e. Fountain room (level 1, room 4)
- Base room, then a mazestone meta 3 ring at x and z 5..10, y1, and flowing water (D) at x and z 6..9, y1 (a basin with flowing water).

### 2f. Vault room (level 2, room 4)
- Mazestone walls: y1..4 meta 3 outer, y2..3 meta 1 inner, footprint 0..15.
- Centre 6..9 x 2..3 x 6..9 is air.
- Wooden pressure plates (aP) in rings at y2 and y0 at the 5 and 10 lines; sand ring at y4 and at the 5..10 edges. Whether the plates are traps: **unverified**.
- Four chests at (7,2,6), (8,2,9), (6,2,7), (9,2,8). Treasure: the vault table (TFTreasure field `labyrinth_vault`) placed at (8,2,6), (7,2,9), (6,2,8), (9,2,7). **Oddity:** each treasure cell is one block from its chest (see Oddities).

### 2g. Spawner-chest room (levels 1 and 2, rooms 5 and 6)
- Base room, then four pillar enclosures at (3,3), (10,3), (3,10), (10,10), each 3 x 4 x 3: mazestone meta 2 at each corner column y1..4; iron bars column walls at y2..3; oak stairs (aw) at y1 and y4 on each side, facing outward; planks at (1,1,1) and (1,4,1) inside each enclosure.
- Spawner at (4,2,4): mob "Minotaur" (spawner name via the TF creature table).
- Treasure: the labyrinth room table (`labyrinth_room`) at (4,2,11) and (11,2,4).
- Trap: one wooden pressure plate at (11,1,11), with TNT (ap) at (10,0,11), (11,0,10), (11,0,12), (12,0,11) below it.

### 2h. Mushroom room (level 2, rooms 2 and 3)
- Base room, then the mycelium and mushroom roll of 2c over 1..13.
- Medium mushrooms (`makeMediumMushroom`, arguments = centre (mx, my, mz) and block). Each is a cap plus a stem:
  - Cap: 3 x 3 at level my, centred on (mx, mz). Cell metas: centre 5; (mx+1, mz) 6; (mx+1, mz+1) 9; (mx, mz+1) 8; (mx-1, mz+1) 7; (mx-1, mz) 4; (mx-1, mz-1) 1; (mx, mz-1) 2; (mx+1, mz-1) 3.
  - Stem: column at (mx, mz) meta 10 for y from 1 up to my-1 (none when my = 1).
  - The five mushrooms:
    - red at (5, 2, 9): stem y1; cap at y2.
    - red at (5, 3, 9): stem y1..2; cap at y3. Its stem overwrites the centre of the first cap at y2 (order as written).
    - red at (9, 2, 5): stem y1; cap at y2.
    - brown at (6, 3, 4): stem y1..2; cap at y3.
    - brown at (10, 1, 9): no stem; cap at y1 (on the floor layer).
- Single trim blocks (block, meta, x, y, z), as written:
  - red: 15 (1,2,1); 5 (1,3,1); 9 (2,3,1); 9 (1,3,2).
  - brown: 15 (14,3,1); 5 (14,4,1); 7 (13,4,1); 7 (14,4,2); 15 (1,1,14); 5 (1,2,14); 3 (2,2,14); 3 (1,2,13); 5 (14,1,14); 1 (13,1,14); 1 (14,1,13).

## 3. Corridors and dead ends (5 x 5 x 5, rotation from the open side)

Common: all corridors and dead ends are 5 x 5 x 5; the open side is the rotation. The base wall is a fence frame with 2 x 2 air at the centre.

- **Plain corridor:** fence frame at x 1..4, y 1..4, z 2..3 with air 2..3 x 1..3 x 2..3. Nothing else.
- **Iron-fence corridor:** mazestone meta 3 top band at y4; mazestone meta 2 lower band at y1..3; iron bars at x 2..3, y 1..3, z 3.
- **Root corridor (level 1):** for x 1..4 and z 0..4, with chance 1/(x+2) place dirt at y6 with a TF plant (meta 14) from y 6 minus length up to y5 (length 0..5); in addition gravel at y1 and y2 with chance 1/(x+1) each.
- **Shroom corridor (level 2):** mycelium and a red or brown mushroom on each floor cell at chance 1/2 each. Two huge mushroom stems (brown or red mushroom blocks) at random positions (y 1..4), with cap pieces meta 14 at the tops.
- **Plain dead end:** fence frame on the back wall with air; no decoration.

Dead-end decorations (all use the dead-end box):
- **Dead end chest:** planks at (2,1,4) and (3,1,4); oak stairs at (2,1,3) and (3,1,3) (facing from rotation); chest at (2,2,4); the labyrinth dead-end table (TFTreasure field `labyrinth_deadend`) at (3,2,4). Mazestone meta 2 back ring y1..3 and meta 3 top ring y4 on the back wall; iron bars at the centre back.
- **Dead end trapped chest** (extends the dead end chest): tripwire hooks at (1,1,2) and (4,1,2), tripwire at (2,1,2) and (3,1,2), TNT at (0,0,2), (2,0,4), (3,0,4), (2,0,3), (3,0,3). Hook meta from rotation. Tripping the wire fires the TNT under the chest.
- **Dead end fountain:** mazestone meta 1 at x 1..4, y 1..4, z 4 (back wall); flowing water at (2,3,4) and (3,3,4); air at (2,0,3) and (3,0,3) below (basin drop).
- **Dead end lava fountain:** same, with flowing lava at (2,3,4) and (3,3,4); the two lower cells are air.
- **Dead end painting:** torches at (1,3,3) and (4,3,3). No painting entity is placed; the class name says painting but the code places only torches. Fix in the ticket (see Oddities).
- **Dead end torches:** torches on the back wall at x 2..3, y 1..4, z 4, and on both side walls at x 1 and x 4, z 1..4.
- **Dead end roots (level 1):** root corridor rolls across x 1..4 and z 0..4 with chance 1/(z+2).
- **Dead end shrooms (level 2):** as the shroom corridor, but rolls use z+2 and z+1 and the stem x position is 2..4.

## 4. Stronghold: not generated in this version (as far as the source shows)

- The stronghold start builds a stronghold piece at (chunk x*16+2, chunk z*16+2), sets y to -28, walks the components in random order, then picks a new base y (uniform between the top of the start and 35 - 1). Its output is a list of pieces only.
- The stronghold stone picker: stone bricks (bp) with 20 % cracked (meta 2), 30 % mossy (meta 1), 5 % silverfish stone (bo, meta 2, **inferred** as a monster egg), 45 % plain (meta 0). Air when the roll flag is false.
- The map generator picks 3 spots at radius 40..72 chunks around a random angle, 120 degrees apart, requiring a biome from its allowed list: Twilight Forust, Dense Twilight Forust, Highlands, Mushrooms, Twilight Swamp, Twilight Stream, Snowy Forest, Glacier, Twilight Clearing, Clearing Border, Lots of Mushrooms.
- **Nothing in the source constructs the map generator.** The only reference to the stronghold feature is its feature entry ("Knight Stronghold", id 15, structure disabled). Treat as **not generated**; confirm in the running jar before porting it. Do not port it as a live feature unless the feature flag is flipped.

## 5. Hill maze (ComponentTFHillMaze): not used by any code in the source

- Constructor takes a hill size 1..3: maze size 11 (size 1), 19 (size 2), 27 (other). Radius = size x 2, diameter = size x 4. Rooms = size / 3 (3, 6, 9).
- Box: air y1..3 over the diameter, floor mazestone meta 0 at y0, roof mazestone meta 0 at y4.
- Maze: walls mazestone meta 3, torch rarity 0.05, seed = world seed + box corner. Rooms carved 1 cell each (not within 3 of another room), backtracker from (0,0), four exits added, copied at y1.
- Each room (3 x 3 cell centre at cell (x*4+2, z*4+2)): one spawner at a random spot within 8 x 8 (offset -4..+3); mob chosen 1/3 each from Spider, Skeleton, Zombie. Plus one labyrinth room treasure at a random spot, and a second one 1 in 4.
- **Where it is used: nowhere in the source.** No call site (the hill features build the hollow hill class instead). Mark **unverified / dead code** until a call site is found.

## 6. Biome check (fixes the "Snowy Forest" and "Twilight Clearing" rows in twilight_forust.partE.md)

Biome climate fields: temperature, rainfall, base height (min), height variation (max). Labels for height are **inferred** from the plains values (Clearing sets temperature 0.8 and rainfall 0.4, the plains values).

| Field | Snowy Forest | Twilight Clearing |
|---|---|---|
| Java class | TFBiomeSnow | TFBiomeClearing |
| Display name | Snowy Forest | Twilight Clearing |
| Colour (set in TFBiomeBase) | 0xCCFFFF | 0x349B34 |
| Temperature | 0.125 | 0.8 |
| Rainfall | 0.9 | 0.4 |
| Base height | not set in the class: inherits TFBiomeBase (**unverified**) | 0.01 |
| Height variation | not set in the class: inherits TFBiomeBase (**unverified**) | 0.0 |
| Trees per chunk | 7 (set) | none |
| Canopy per chunk | none | none |
| Grass per chunk | 1 (set) | 10 (set) |
| Flowers per chunk | base value (not set) | 4 (set) |
| Tree generator | 1 in 3 an unnamed generator, else another unnamed generator (both **unverified**) | none |
| Ground cover | base (not set): **unverified** | tall grass (aa, meta 1), always |
| Snow | falls (snow override) | base (**unverified**) |
| Rain | off (rain override) | base (**unverified**) |
| Creatures (base list from TFBiomeBase, both) | Bighorn 12 (4..4), Boar 10 (4..4), one unnamed creature 10 (4..4, **unverified**), Deer 15 (4..5), one unnamed creature 5 (4..4, **unverified**), Tiny Bird 15 (4..8), Squirrel 10 (2..4), Bunny 10 (4..5), Raven 10 (1..2) | same list |
| Ambient (both) | Mobile Firefly 10 (8..8) | same |
| Surface blocks | base (TFBiomeBase does not set them: **unverified**) | base |

Corrections to the partE rows:
- Snowy Forest has **no penguins**. Penguins belong to the Glacier biome (partE line 65). Remove "Penguin? no" from the Snowy Forest row.
- Snowy Forest keeps the 9-creature base list above; it does not replace it.
- Twilight Clearing has **no trees and no canopy**; the "drop" note (base 2 at 1 in 4, or clearing forcing 1) is not in either class: drop the claim (**unverified** either way).

## Oddities and bugs (with port recommendation)

1. **Treasure one block off from its chest** (vault room 2f, dead-end chest 3): the treasure call names a cell next to the chest block. Port: put the loot in the chest cell itself. (Carried over from the earlier pass; not re-read this pass.)
2. **Stronghold is dead** (section 4). Port: skip, or add only with the feature flag flipped and tested.
3. **Hill maze is dead** (section 5). Port: skip, or build with its own feature entry once one exists.
4. **Dead-end painting places torches, not a painting** (section 3). Port: give it a real painting entity or rename it "torch dead end" with a painting-looking wall; decide in the ticket.
5. **Boss room has no chest block** (2c): treasure is placed directly on the four corner cells. Port: place a chest at each treasure cell.
6. **Mushroom room chance, corridor roll and dead-end roll reuse the same random numbers** (levels 1 and 2 use z+2 in some rolls and dist in others): keep both as read; do not "fix" silently.
7. **Labyrinth monster table has unnamed monster classes** (section 1e): name them before porting (**unverified**).
8. **Level 2 bedrock slab** (1e): the bedrock fills the whole maze area from y -1 to y 6 before carving. Port: keep, since it is the only thing that stops the boss floor from being dug out.
9. **Boss room does not build the base room** (2c): no base floor ring, only the fences, the floor roll, the corners, the dais and the boss. Port: keep as read.

## Unread / unverified (short list)

- Maze grid algorithm (`TFMaze`): named only.
- Contents of the labyrinth room, dead-end and vault treasure tables: names only.
- TFFeature labyrinth monster list after line 275: not read.
- Mazestone meta names: not read.
- Block ids past the block table: inferred from vanilla order (silverfish stone, fences, stone bricks, and the rest of the block table are read).
- Snow and clearing surface blocks and ground cover from the base biome class: not read.
