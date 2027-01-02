# Twilight Forust outline, part G (features, map placement, structure components, hollow tree, Nagastone joins)

Source: `assets/decompiled/TwilightForest` (read with java-show). Clean-room: behaviour only. Vanilla blocks, items and mobs are shown as labels (`vanilla block A`, `unverified vanilla mob`) because their names were not confirmed; the source refers to them by obfuscated field or class names. `vanilla-147-names.md` was not present, so every vanilla label is **unverified**. Coordinates below are relative to the component origin unless marked "world".

Notes on method: `Maze` here is `TFMaze` (the generic maze grid used by Hedge Maze and the Labyrinth parts). The Minotaur maze, stronghold, lich tower and dark tower are not in this part.

## 1. Feature table (TFFeature)

Every feature has an id, a display name, a size 0-3 (used as the ring distance in the nearest-centre search), a flag "decorations on" (default off), and a flag "structure on" (default on; `disableStructure` turns it off). Source: TFFeature, constructor and static fields.

| id | name | size | decorations | structure | notes |
|---|---|---|---|---|---|
| 0 | No Feature | 0 | off | off | placeholder for "no feature here" |
| 1 | Small Hollow Hill | 1 | on | on | hill component, level 1 |
| 2 | Medium Hollow Hill | 2 | on | on | hill component, level 2 |
| 3 | Large Hollow Hill | 3 | on | on | hill component, level 3 |
| 4 | Hedge Maze | 2 | off | on | hedge maze component |
| 5 | Naga Courtyard | 3 | off | on | courtyard component |
| 6 | Wizard Tower | 1 | off | on | tower main (not in this part) |
| 7 | Glacier Maze | 2 | off | off | no structure; biome-driven only |
| 8 | Quest Island | 1 | off | off | no structure |
| 9 | Quest Grove | 1 | off | on | quest grove component |
| 10 | Druid Grove | 1 | off | off | no structure |
| 11 | Floating Ruins | 3 | off | off | no structure |
| 12 | Hydra Lair | 2 | off | on | hydra lair component |
| 13 | Labyrinth | 3 | on | on | maze ruins component (minotaur maze is another worker's) |
| 14 | Dark Tower | 1 | off | on | another worker |
| 15 | Knight Stronghold | 3 | off | off | another worker |
| 255 | Underground | 0 | off | on | id used for underground spawns only |

Every feature also gets one ambient creature entry at construction (vanilla class, weight 10, group 8-8, unverified label).

### Spawn lists per feature (weight, min group, max group)

Each `addMonster` line is (mob, weight, min, max). Vanilla mobs are labelled by class role because their class names are obfuscated.

- **Wizard Tower** (feature 6): unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (1, 4-4); unverified vanilla mob (1, 1-4); EntityTFDeathTome (10, 4-4).
- **Small Hollow Hill** (1): unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); EntityTFRedcap (10, 4-4); EntityTFSwarmSpider (10, 4-4); EntityTFKobold (10, 4-8).
- **Medium Hollow Hill** (2): EntityTFRedcap (10, 4-4); EntityTFKobold (10, 4-8); unverified vanilla mob (10, 4-4); EntityTFSwarmSpider (10, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); EntityTFFireBeetle (5, 4-4).
- **Large Hollow Hill** (3): EntityTFRedcapSapper (1, 1-4); EntityTFSlimeBeetle (5, 4-4); EntityTFRedcap (10, 4-4); EntityTFRedcapSapper (2, 1-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (1, 1-4); EntityTFWraith (2, 1-4); EntityTFFireBeetle (10, 4-4); EntityTFSlimeBeetle (10, 4-4); EntityTFPinchBeetle (10, 2-4).
- **Labyrinth** (13): EntityTFMinotaur (20, 2-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); EntityTFMazeSlime (10, 4-4); unverified vanilla mob (1, 1-4); EntityTFFireBeetle (10, 4-4); EntityTFSlimeBeetle (10, 4-4); EntityTFPinchBeetle (10, 2-4).
- **Underground** (255): unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (1, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (1, 1-4); EntityTFKobold (10, 4-8).
- **Dark Tower** (14): EntityTFTowerGolem (10, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (10, 4-4); unverified vanilla mob (2, 1-4); EntityTFMiniGhast (10, 1-4); EntityTFTowerBroodling (10, 8-8); EntityTFPinchBeetle (10, 2-4); EntityTFTowerGhast in the second list (10, 1-4); water creature vanilla mob W1 (10, 4-4). (Dark tower is another worker's.)

The per-feature spawn lists are used by the chunk spawner through `getSpawnableList`. Whether a feature list overrides the normal biome list is unverified (the call site is not read).

## 2. Feature lookup and caching (TFFeature, TFWorldChunkManager, TFFeatureCache)

Rules in order:

1. `getFeatureDirectlyAt(chunkX, chunkZ, world)`: if the world's chunk manager is the Twilight one, ask it whether the chunk is a feature chunk (at block `chunkX*16, chunkZ*16`). If yes, return the feature for that chunk; otherwise return "No Feature". Any other world returns "No Feature".
2. `isInFeatureChunk`: if a cache entry exists, it is a feature chunk when its stored feature id is greater than 0. Otherwise it is a feature chunk when one of the chunk's sampled biomes is the major-feature marker biome (no-cache path, sampled from the biome cache).
3. `getFeatureAt`: cache entry's feature id if present, otherwise `generateFeatureFor(chunkX, chunkZ)`.
4. `generateFeatureFor(chunkX, chunkZ, world)` (the real rule):
   - Biome at the chunk centre (block `chunkX*16+8, chunkZ*16+8`).
   - Random source seeded with `worldSeed + chunkX*25117 + chunkZ*151121`; `r = nextInt(16)` (0-15).
   - Biome overrides, checked in this order:
     - glacier biome: Glacier Maze.
     - Twilight lake biome: Quest Island.
     - enchanted forest biome: Quest Grove.
     - fire swamp biome: Hydra Lair.
     - clearing or clearing border biome: Labyrinth.
     - dark forest biome: if `r % 3 == 1` (r in {1,4,7,10,13}, 5 of 16) then Dark Tower; otherwise fall through.
   - Table by `r` (applies to all other biomes; in a swamp, r=13 gives Hydra Lair instead of Naga Courtyard):

     | r | feature | chance |
     |---|---|---|
     | 0-6 | Small Hollow Hill | 7/16 |
     | 7-9 | Medium Hollow Hill | 3/16 |
     | 10 | Large Hollow Hill | 1/16 |
     | 11-12 | Hedge Maze | 2/16 |
     | 13 | Naga Courtyard (Hydra Lair in swamp) | 1/16 |
     | 14-15 | Wizard Tower | 2/16 |

5. `getNearestCenter(cx, cz)`: search rings radius 1, 2, 3 around the chunk. In each ring, the first chunk whose feature size equals the ring radius wins; the result is block `x*16+8, z*16+8` of that chunk. If nothing, returns `(0,0)`.
6. `getNearestFeature` and `getNearestFeatureIncludeMore`: ring search radius 1-3; the first chunk with any feature other than "No Feature" wins (the second variant does not check size).

### Feature-chunk layer chain (world generation)

`GenLayerTF.makeTheWorld(seed)` builds the biome layers. The feature branch, in order, is:

1. `GenLayerTFMajorFeatures(1)`: fills every tile with the major-feature marker biome.
2. `GenLayerTFFeatureZoom.multipleZoom(1000, features, 4)`: four zoom passes.
3. `GenLayerTFMinorFeatures(700, ...)`: minor features (not read).
4. `GenLayerTFClearMajorFeatures(700)`: for each tile that is a real biome (neither 0 nor the marker), if any tile in the forward 9x9 window (x..x+8, z..z+8 of the input) is the marker, the tile becomes 0; marker tiles are untouched.
5. `GenLayerTFClearMinorFeatures(701)`: not read.
6. Four more zoom passes (`multipleZoom(1004, ..., 4)`), then `GenLayerTFReinsertFeatures(100, ...)` writes these features back into the biome output.

Result: a chunk is a feature chunk when its final biome sample contains the marker. The spacing and density come from steps 1-6. **Unverified:** the exact spacing in chunks, because the minor-feature and reinsert layers are not read. Give the port the chain above and the chunk rules, and check the spacing against the world.

### Feature cache file

`TFFeatureCache` keeps a map keyed by chunk coordinates plus a list of new entries. Each entry (`TFFeatureCacheData`) stores chunk x, chunk z, a byte feature id and a byte status. Saved to the world file `twilight.fc`. `addData` writes a new entry. The save and load routines are **unverified** (not read).

## 3. Major feature map (MapGenTFMajorFeature, MapGenBase4096)

- `MapGenBase4096.generate`: reads two random longs from the world seed (`long1`, `long2`). For each chunk in the range `cx ± range` (range field value unverified), reseeds with `gx*long1 ^ gz*long2 ^ worldSeed` and calls `recursiveGenerate` for that chunk. Caves and ravines (other workers) use this base.
- `MapGenTFMajorFeature.canGenerate(chunkX, chunkZ)`: true when the feature at that chunk has its structure flag on.
- `MapGenTFMajorFeature.build(chunkX, chunkZ)`: seeds with the world seed, reads two longs `r1`, `r2`; reseeds with `(chunkX*r1) ^ (chunkZ*r2) ^ worldSeed`; discards one int; builds `StructureTFMajorFeatureStart(world, random, chunkX, chunkZ)`.

### Structure start (StructureTFMajorFeatureStart)

- Feature = `getFeatureDirectlyAt(chunkX, chunkZ)`.
- Start point: x = chunkX*16+8, z = chunkZ*16+8, y = sea level + 1 (sea level constant unverified).
- First component chosen by feature:
  - Naga Courtyard: `ComponentTFNagaCourtyard`.
  - Hedge Maze: `ComponentTFHedgeMaze`.
  - Small/Medium/Large Hollow Hill: `ComponentTFHollowHill` with level 1, 2 or 3.
  - Wizard Tower: `ComponentTFTowerMain` (other worker).
  - Quest Grove: `ComponentTFQuestGrove`.
  - Hydra Lair: `ComponentTFHydraLair`.
  - Labyrinth: `ComponentTFMazeRuins` (other worker).
  - Dark Tower: `ComponentTFDarkTowerMain` at y-1 (other worker).
  - Any other feature: no structure.
- The first component then places its children (`a(component, list, random)`).
- If the first component is the wizard tower or dark tower main, the whole piece is moved to average ground: `offY = (int)((biome.D + biome.E) * 8)`, plus 4 for dark forest; shift by `offY` if positive. Biome fields D and E are unverified names.

## 4. Structure base helpers (StructureTFComponent)

- Bounding box from an origin and min/max offsets, rotated by direction 0-3: dir 0 keeps offsets; dir 1 maps x to `x - maxZ + minZ` and z to `z + minX`; dir 2 negates both; dir 3 maps x to `x + minZ` and z to `z - maxX`. Default is dir 0.
- Coordinates in the component: `a(x,z)` and `b(x,z)` convert local to world using the component's facing (0: +x, +z; 1: -z, +x; 2: -x, -z; 3: +z, -x). `a(y)` adds the box base y.
- `placeSpawnerAtCurrentPosition(world, x, y, z, mobId, box)`: if inside the box and the target is not already a spawner, set a spawner block (vanilla spawner) and set its mob name. Returns the entity. `placeSpawnerRotated` does the same with a rotation offset.
- `placeTreasureAtCurrentPosition(...)`: if inside the box and the target is not already a chest, generate the treasure table at that spot (with a random source for the normal version, and none for the rotated version). `placeTreasureRotated` is the rotated version.
- `offsetTowerCoords`: a helper that gives the position one step outside a tower's door, from direction 0-3 and tower size.
- `getStairMeta(dir)`: maps facing+dir to a stair orientation meta: (0->0, 1->2, 2->1, 3->3). `getLadderMeta(dir)`: (0->4, 1->2, 2->5, 3->3).
- `nullifySkyLight`: sets the sky light to 0 in a box (used for hidden rooms).
- Block placement uses the box as a clip; nothing is placed outside it.

## 5. Hollow Hill (ComponentTFHollowHill; levels 1, 2, 3)

**Size.** Level `s` = 1, 2 or 3. Radius = `(2s+1)*8 - 6`: level 1 = 18, level 2 = 34, level 3 = 50. Bounding box: x and z from `-radius` to `+radius` around the origin; y from origin-3 to origin+7 (height 11 incl.).

**Hill shape.** `isInHill(x, y, z)` (3D): centre at (min x + radius, min y, min z + radius); vertical distance is doubled, so the shape is a sphere of radius `radius` squashed to half height. Surface points (2D picks) use the circle of radius `radius` centred at (radius, radius). Random hill points are picked by rejection from the square 0..2r.

**Per level, counts (all placed in random hill points):**

| level | spawners | chests | ore stalactites | stone stalactites up (length 1.0 or 1.9 for level 1) | stone stalactites down (length 0.9) |
|---|---|---|---|---|---|
| 1 | 1 | 2 | 128 | 128 | 128 |
| 2 | 4 | 6 | 256 | 256 | 256 |
| 3 | 9 | 12 | 512 | 512 | 512 |

- Stalactites: `TFGenCaveStalactite` helper (not read, **unverified**). Ore stalactites use `makeRandomOreStalactite(level)`. Stone stalactites use stone block (length `rand*length`, up or down).
- Random per call uses a seed of `worldSeed + dx*dz`.

**Spawners.** Each spawner: random hill point, y = origin + rand(4) (0-3). Mob chosen per level:

- Level 1 (`getLevel1Mob`): 3/10 Swarm Spider; 3/10 Spider (vanilla); 2/10 Zombie (vanilla); 1/10 Silverfish (vanilla); 1/10 Redcap. Spider and zombie are string ids and kept as given.
- Level 2 (`getLevel2Mob`): 3/10 Redcap; 3/10 Zombie (vanilla); 2/10 Skeleton (vanilla); 1/10 Swarm Spider; 1/10 Cave Spider (vanilla).
- Level 3 (`getLevel3Mob`), out of 11: 1 each Slime Beetle, Fire Beetle, Pinch Beetle; 3 Skeleton (vanilla); 3 Cave Spider (vanilla); 1 Creeper (vanilla); 1 Twilight Wraith (values 10 and default).

**Chests.** Each chest: random hill point, y = origin (0). Loot table: `hill1` for level 1, `hill2` for level 2, `hill3` for level 3 (table contents **unverified**; the table is in the treasure class, not read). Random source = `worldSeed + x*z`. Under the chest: vanilla block B at y-1 (unverified).

**Random rules.** Points are rejection-sampled inside the hill. Nothing spawns outside the box. Level 3 has an empty branch (no extra content).

## 6. Hydra Lair (ComponentTFHydraLair, extends Hollow Hill level 2)

- Hill level 2, origin lifted by 2 (y+2). Radius 34.
- Suppresses the normal hill step (no spawners, no chests, no first-pass stalactites).
- Places 64 ore stalactites, 64 stone stalactites up (length 1.0), 8 stone stalactites down (length 0.9).
- Boss spawner (TF boss spawner block, meta 2) at relative (27, 3, 27). Hydra boss is another worker's.

## 7. Naga Courtyard (ComponentTFNagaCourtyard)

**Size.** Radius 46; diameter 93 (cells 0..93 inclusive). Box: x and z from -46 to +46; y from origin-1 to origin+9.

**Floor (y=0), per column:** with 1/3 chance, vanilla block C at y=0 and, with 1/20 chance, vanilla block D at y=1 (else air). Otherwise vanilla water at y=0 and nothing above.

**Outer walls** (4 edges, x=0, x=93, z=0, z=93): for y 0..3, stone brick random meta 0-2 on every edge cell; y=4 cap is vanilla block D meta 5 on every edge cell.

**Nagastone accent on the walls.** Using `coord mod 23` along the edge (same table for x edges and z edges; z edges use the listed coordinates, with the meta lists differing as shown):

- For x edges (cells on the x=0 and x=93 side wall use the x coordinate; the table is applied to both z=0 and z=93 walls):
  - mod 2: y3 meta 7, y2 meta 14, y1 meta 11.
  - mod 3: y3 meta 3, y1 meta 12.
  - mod 4, 8, 16, 20: y1 meta 12.
  - mod 5, 9, 17: y3 meta 7, y2 meta 14, y1 meta 10.
  - mod 6, 10, 14, 18: y3 meta 12.
  - mod 7, 15, 19: y3 meta 6, y2 meta 14, y1 meta 11.
  - mod 11: y3 meta 6, y2 meta 14, y1 meta 14 (no break; falls into the default and does nothing more).
  - mod 13: y3 meta 7, y2 meta 14, y1 meta 14.
  - mod 21: y3 meta 2, y1 meta 12.
  - mod 22: y3 meta 6, y2 meta 14, y1 meta 10.
- z edges (x=0 and x=93 walls): same modulus and y layers but metas: mod 2 y3 5, y2 14, y1 9; mod 3 y3 1, y1 13; mod 4/8/16/20 y1 13; mod 5/9/17 y3 5, y2 14, y1 8; mod 6/10/14/18 y3 13; mod 7/15/19 y3 4, y2 14, y1 9; mod 11 y3 4, y2 14, y1 14 (fall-through as above); mod 13 y3 5, y2 14, y1 14; mod 21 y3 0, y1 13; mod 22 y3 4, y2 14, y1 8.

**Pillars.** 20 pillars at random (rng seeded `worldSeed + box.minX * box.minZ`) with x, z in 2..(diameter-3). Each pillar:
- Base: 3x3 of vanilla block F meta 0 at y=1 (y+0), with the centre being the shaft.
- Shaft: 8 tall (height = 8). Each layer: random stone brick meta 0-2 at the centre; for layers above the base, 1/2 chance of a vanilla block G on one side (facing by side), else 1/4 chance of a Firefly block (TF) on one side.
- Cap: 3x3 at y+8 of vanilla block F, the centre meta 5.

**Boss.** Boss spawner (TF boss spawner block, meta 0) at relative (47, 2, 47) (radius + 1 on both axes). Naga boss is another worker's.

## 8. Quest Grove (ComponentTFQuestGrove)

**Size.** Radius 13. Box: x and z from -13 to +13; y from origin to origin+9.

**Layout.**
- Four walls, one per facing (the same routine runs four times, rotating the facing each time). Each wall, in local coordinates:
  - Three hollow arch frames (5 wide, 6 tall, stone brick meta 1) with origin x = 3, 11, 19 at y -1, z 0.
  - Stone brick meta 3 at (0,0,0), (0,1,0), (0,2,0), (0,3,0), (1,3,0), (2,3,0), (8,3,0), (9,3,0), (10,3,0), (16,3,0), (17,3,0), (18,3,0), (24,3,0), (25,3,0).
  - Stone brick meta 3 at (6,0..4,6), (7,4,6), (8,4,6), (18,4,6), (19,4,6).
  - A 9x9 ring of stone brick meta 1 at x 9..17, y -2..6, z 5..6: only cells with x or y in {0,1,7,8} (relative to the ring) are set, two layers deep.
- Floor: 7x7 at y=-1 (world floor), the outer ring at x=10 and x=16 or z=10 or z=16 is placed with 1/2 chance, the middle ring (x or z 11 or 15) with 2/3 chance, the inside with 100 %. Block: stone brick meta 1.
- Centre column: wool at (13, 5, 19) meta 4 (unverified block).
- Dispenser (vanilla dispenser, facing 2) at (13, 6, 20). Its four slots get one item of kind I each (damage random 0-15). Item kind I unverified.
- Quest ram: one `EntityTFQuestRam` at (13, 0, 13), home position set to the centre with a 13-block radius. Spawned once per structure (flag).
- Both the dispenser and the ram are placed only if inside the box, and only once.

## 9. Leaf Sphere (ComponentTFLeafSphere)

- Constructed with a centre and radius R. Box = centre ± R.
- Fills an octahedral-cube blob: for each offset (dx, dy, dz) in 0..R, `dist = max-axis + 0.5*mid + 0.25*min` (integer truncation). If `dist <= R`, place leaves at all 8 mirror positions, only into air (`placeBlockIfEmpty`). Leaves: TF leaves block, meta 0.

## 10. Hollow Tree Trunk (ComponentTFHollowTreeTrunk, and branches)

**Trunk.** `height = rand(64) + 32` (32-95); `radius = rand(4) + 1` (1-4). Box x..x+2r, y..y+height, z..z+2r.

**Hollow.** `hollow = radius / 2` (integer). For each block in the box: `dist = max(|dx-r|, |dz-r|) + min(...)*0.5` (integer). If `hollow < dist <= radius`: TF log (meta 0). If `dist == hollow` and `dx == hollow + radius`: ladder meta 4 (a door opening, unverified).

**Crown.** After the trunk, a leaf sphere of radius 3 at the top centre. Then `numBranches = rand(3) + 3` (3-5) medium branches at heights `int(height*rand*0.9) + height/10`, rotation random in 0..1, length 4, tilt 0.35, leafy. Then the full crown:
- Ring A: height `height - crownR`, `crownR = radius*4 + 4`; tilt 0.35; length `crownR`; 2 + bvar..bvar+2 branches (bvar = radius+2); size 2 (large), leafy.
- Ring B: height `height - crownR/2`; tilt 0.28; same length and branch range; size 1 (medium), leafy.
- Ring C: height `height`; tilt 0.15; length `crownR`; 2..5 branches; size 2 (large), leafy.
- Ring D: height `height`; length `crownR/2`; tilt 0.05; bvar..bvar+2 branches; size 1 (medium), leafy.
- Each ring: `numBranches = rand(max-min+1) + min`; branches at rotations `i/numBranches + offset` (offset random 0..1) for `i` in 0..numBranches (inclusive), so numBranches+1 branches.

**Branch geometry.** `translate(start, length, angle, tilt)`: destination = start + (sin(2*pi*angle)*sin(pi*tilt)*length, cos(pi*tilt)*length, cos(2*pi*angle)*sin(pi*tilt)*length), each rounded (integer). Start is the trunk point at `(x+radius, y+branchHeight, z+radius)` moved outward by `radius` and the 0.5 factor (as in source).

**Medium branch** (`ComponentTFHollowTreeMedBranch`): draws a 3D Bresenham line of TF log (meta 0) from src to dest (the bounding box is the line's extent). If leafy:
- Leaf spheres: `n = min(rand(3)+1, length/5)`, each at a random fraction 0.2-0.8 of length along the branch, radius 2; plus one radius-2 sphere at the end.
- Sub-branches: `n = min(rand(3)+1, length/5)` small branches at fraction `0.2-1.0` of length, rotated by `angle + (0.8/n*i - 0.4)`, tilt `tilt * (0.15-0.9)`, length `0.4*length`.

**Large branch** (extends medium): main line of log, plus `rand(3)` reinforcing parallel lines (offset by one block along the axes). If leafy: radius-3 leaf sphere at end. Medium sub-branches: `rand(length/6) + rand(2) + 1`, fraction 0.3-0.6, length 0.6*length, angle +- up to 0.225 (alternating sign). Small sub-branches: `rand(2)+1`, fraction 0.25-0.5, length `max(0.3*length, 2)`, angle +- up to 0.25.

**Small branch** (extends medium): if leafy, one radius (rand(2)+1) leaf sphere at end. No log of its own beyond the line.

**Unverified:** the exact Bresenham drawing and the `translate` rounding are read; the medium-branch spacing constants are as read.

## 11. Nagastone joins (BlockTFNagastone, from line 80 on)

Meta layout: low 2 bits = orientation (0-3); bits 2-3 (value 0, 4, 8, 12) = piece type:
- type 0 = head (no connection in the joint), type 4 = body with the shape up/down-connected, type 8 = body, type 12 = the middle body piece with two connections.
Line 80 starts inside the placement routine; the lines before it were not read (**partly unverified**: the initial type choice).

**Joining rule (read):**
1. A piece with type 0 (head) tries `placePerfectFitBody` first; if that fails, it tries `placePerfectFitHead`.
2. `placePerfectFitBody`: find up to two neighbours among the six sides (`getPosibleConnection`). If there are two:
   - if the two are opposite (2 and 3), set type 12 meta 12 (straight);
   - if the sum is 1 (sides 0 and 1), set meta 13 (vertical bend);
   - if the sum is 9, meta 14;
   - if one side is 4 (down): meta `4 | other`;
   - if one side is 5 (up): meta `8 | other`;
   - otherwise meta 15 (all-around);
   - if three or more neighbours, returns false.
3. `placePerfectFitHead`: if exactly one horizontal connection (sides 0-3, not sides 4-5), set orientation: 0 -> 1, 1 -> 0, 2 -> 3, 3 -> 2.
4. A neighbour update (`neighborChanged`) re-runs the body or head rule for pieces of the same block.

**Face rule by side and orientation (type 0 head, type 4/8 body, type 12 middle).** Sides: 0 = down, 1 = up, 2 = north (-z), 3 = south (+z), 4 = west (-x), 5 = east (+x). The number is the texture index shown on that face.

Table (texture index per side; type 0 = the head/cap pieces):

| piece | orient | down(0) | up(1) | N(2) | S(3) | W(4) | E(5) |
|---|---|---|---|---|---|---|---|
| head (0) | 0 | 70 | 68 | 67 | 66 | 64 | 65 |
| head (0) | 1 | 70 | 68 | 66 | 67 | 65 | 64 |
| head (0) | 2 | 70 | 68 | 65 | 64 | 67 | 66 |
| head (0) | 3 | 70 | 68 | 64 | 65 | 66 | 67 |
| body (4) | 0 | 66 | 68 | 66 | 78 | 72 | 73 |
| body (4) | 1 | 66 | 68 | 76 | 66 | 73 | 72 |
| body (4) | 2 | 66 | 68 | 73 | 72 | 66 | 76 |
| body (4) | 3 | 66 | 68 | 72 | 73 | 78 | 66 |
| body (8) | 0 | 70 | 66 | 66 | 76 | 74 | 75 |
| body (8) | 1 | 70 | 66 | 78 | 66 | 75 | 74 |
| body (8) | 2 | 70 | 66 | 75 | 74 | 66 | 76 |
| body (8) | 3 | 70 | 66 | 74 | 75 | 76 | 66 |
| middle (12) | 0 | 71 | 69 | 77 | 77 | 66 | 66 |
| middle (12) | 1 | 71 | 69 | 66 | 66 | 77 | 77 |
| middle (12) | 2 | 66 | 66 | 77 | 77 | 77 | 77 |
| middle (12) | 3 | 66 | 79 | 77 | 77 | 77 | 77 |

Other meta values (type bits not 0, 4, 8, 12) return 0 (no texture). Type 12 orientations 2 and 3 are listed as read; their lower-face values match the source.

**Placement and item drops.** Item form has two entries (meta 1 and meta 13). Stack size is the default for block items (**unverified** whether the block sets its own max). `getMeta` mapping: meta < 4 gives item meta 1, else 13.

**Facing on placement.** `determineOrientation` takes the player yaw quadrant and returns 0, 3, 1 or 2. The piston-style orientation check sets the type to 4 (body above a body) or 8 (body below) when a neighbour is directly below or above.

**Texture file.** Textures come from the TF terrain sheet (path in source). Replacement textures are needed.

## Oddities and bugs

- Quest Grove and Naga Courtyard use shared unnamed vanilla blocks whose names are unverified: rebuild with the right vanilla names before shipping.
- Naga Courtyard `case 11` and Hollow Tree branch ring code fall through `case 12`/`default` (no break). The port should keep the written result (only the listed placements), not add more.
- Hollow Hill level 3 has an empty branch (no extra content): nothing to port.
- `getLevel1Mob` uses string ids "Spider", "Zombie", "Silverfish" (vanilla); those are kept as given.
- Feature chunk spacing is set by layers that were not fully read (minor-feature and reinsert layers). Recommend the port keep the same layer chain and compare spacing in a test world.
- The Clear layer sets tiles to 0 (not to the marker) when a marker is in their forward window. Keep as read.
- `getNearestCenter` returns `(0,0)` if no feature is found within radius 3.
- Stone stalactite and ore stalactite generators (`TFGenCaveStalactite`), the treasure tables (hill1-3, hedgemaze) and `TFTreasure` contents are **unverified** (not read).
- Unverified: the Naga courtyard block letters C to H and the mob labels (class names not in the name table; no spawn-list evidence for a vanilla mob name).
- Feature cache save/load (`twilight.fc`) and the `isInFeatureChunk` cache vs no-cache consistency are partly unverified.

## 12. Maze grid (TFMaze, used by hedge maze and labyrinth parts)

- Grid: width x depth cells held in a raw grid of (2*width+1) by (2*depth+1). Cell (x, z) is raw (2x+1, 2z+1). Raw cells with both coordinates even are posts. Raw value 0 is a solid wall cell; any other value is open (room 5, door 6). Out-of-bounds reads return the minimum int.
- Wall between two neighbours sits at the raw cell between them (east/west at (2x+2, 2z+1) and (2x, 2z+1); north/south at (2x+1, 2z+2) and (2x+1, 2z)).
- Defaults: oddBias 3, evenBias 1, tall 3, head 0, roots 0. Wall and root blocks are the maze stone (meta 2 wall, meta 0 root). Torch rarity 0.75.
- copyToWorld(world, dx, dy, dz): for each raw cell that is 0, the world cell is (dx + x/2*(evenBias+oddBias), dz + z/2*(evenBias+oddBias)). Post cells (even, even) write head blocks above the wall, wall blocks from dy up for tall blocks, and root blocks under dy. Cells (even, odd) and (odd, even) write evenBias by oddBias columns of the same stack at the offset. Type 4 mazes may replace a post with a canopy tree (shouldTree).
- Finally placeTorches(world).
- Not read in this pass: carveToWorld, the cell-carving algorithm that fills the raw grid, placeTorches, and shouldTree. The carving algorithm remains a gap.
