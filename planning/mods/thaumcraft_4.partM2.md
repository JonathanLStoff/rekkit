# Thaumcraft 4 (4.2.3.5) behaviour spec, part M2: golem AI gaps, creature models, renderer textures, Outer Lands rooms

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5`. Written in our own words. Continues `thaumrust_4.partM.md`. Parts G and G2 already cover the fill, empty, home place and drop, liquid, essentia, use item, item pickup and the shared combat tasks; this part only adds what they lack.

## 1. Golem AI gaps (`common/entities/ai/**`)

Terms as in partG2: "delay" is `Config.golemDelay`, checked as `ticks % delay <= 0`. `getGolemStrength()` is the golem's strength stat (per core and upgrades, read from the entity, not re-derived here). Block hardness is the block's `getBlockHardness`.

### 1a. Harvest crops (core 3, priority 2; `interact/AIHarvestCrops`, lines 36-279)
- Start test: no pending target (`delay < 0`), golem on its tick step (delay check) and its path idle. Then a search runs (`findGrownCrop`).
- Search: builds a shuffled list of the columns in a square of radius `distance` (the golem's range) around the golem, checked once each, and in each column looks at heights from golem y - 3 to y + 3. The first grown crop found is the target. Empty list is rebuilt when exhausted, so the search keeps cycling.
- Adjacent follow-up: after a harvest, `checkAdjacent` scans x -2..2, z -2..2, y -1..1 within range and takes the next grown crop, resetting the delay so the next harvest starts at once.
- Walk: the golem looks at the crop every tick and works only while its squared distance to the crop centre is at most 4 (2 blocks).
- Break time: on first work tick, delay = max(10, (20 - 2 x strength) x hardness) ticks. Progress `mod` = delay / round(delay / 6), so it plays a crop sound and sets break-progress animation about 6 times per break. Each sound tick also starts the arm action timer.
- Harvest: count 200 (idle timer). Clickable crops (set in `CropUtils.clickableCrops`) are right-clicked through a fake player, so the block's own click logic runs (e.g. a stage advance). Other crops are broken with a plain world break (drops given normally).
- Upgrade 4 (order) on a broken crop: items dropped within 6 blocks of the golem that are fresh (age < 2 ticks) are thrown away from the golem (small impulse). Then:
  - Nether wart stack with meta 3 (a fully grown wart): if the block the golem's facing points to is a log with wood type 3 (jungle-style marker in the code), it uses one item and places the cocoa block at the crop position with the same facing. The item is consumed.
  - Mana bean: placed as a mana pod on the crop block if the block accepts bonemeal-like growth, otherwise the pod block is placed; the item is consumed.
  - Any other seed or food-seed item: planted on the soil one below, in a 3 x 3 pattern (up to 9 tries, offsets listed in the code), one seed per successful plant.
- Ends with the fake player removed and the action timer started.
- Unverified: the exact effect of the clickable-crop list membership beyond "use right click".

### 1b. Harvest logs (core 7 Lumber, priority 2; `interact/AIHarvestLogs`, lines 20-182)
- Start test: same as crops (delay < 0, tick step, path idle), then `findLog` (search shape not read; unverified).
- Work: only when within 4 blocks squared distance (2 blocks). Break time: delay = max(5, (20 - 3 x strength) x hardness) ticks. Same 6-tick sound/progress pattern as crops.
- After breaking a log, if the block now at the spot is still wood, the golem keeps the same target and starts over (felling a column). Otherwise it runs `checkAdjacent` to find the next log.
- Unverified: `findLog` range and the upward scan, and the exact `harvest` item handling (not read).

### 1c. Fish (core 11, priority 2; `interact/AIFish`, lines 25-258)
- Start test: no target, no pending count, tick step, path idle. Any previous bobber is removed. The search `findWater` picks a water spot; the quality is then scored from its surroundings:
  - for each of the 4 horizontal sides that is water with air above it: +3e-5, plus +3e-5 more if that air is open to the sky;
  - for each such side, each of the 3 blocks straight down that is water: +1.5e-5.
  - So the best spot is a shore with open sky over deep water. Quality is 0 when no side qualifies.
- Plays "random.bow" at volume 0.5 and pitch 0.4 / (random 0.8 to 1.2), spawns a bobber entity at the water spot.
- Per tick while a target exists: the golem looks at the spot (1 block above it). A catch happens when a random float is below `quality + strength x 1.5e-4`.
- On a catch: starts the right-arm timer and yields 1 item, plus one more when upgrade 0 is present and a random 0..9 roll is below the upgrade count.
- Each item's loot: the first pool, the rare pool and the fish pool are the weighted lists in the code (cod 60, salmon 25, clownfish 2, pufferfish 13 for raw fish; the junk pool and rare pool have weights 1 to 10). Exact junk and rare lists are kept in the code; item-level tables are for the item slice.
- Upgrade 2 (smelting): the caught item is replaced with its furnace result when one exists; the drop is also set on fire for 2 seconds.
- Each drop is thrown from the water spot with a short horizontal and upward impulse, pickup delay 20 ticks.
- Sound "random.splash" at volume 0.15 and a splash particle burst (20 to 39 particles) at the bobber.
- Unverified: the search range in `findWater`, and the exact loot weights for the junk and rare pools (only the first two pools were read).

### 1d. Home take (cores 1 and 8, priority 4; `inventory/AIHomeTake`, lines 15-137)
- Start test: golem carries nothing, on tick step, path idle, within 5 blocks of home (squared distance test, `> 5.0` rejects).
- Container: the block one step behind home (home minus its facing vector). If it is an inventory, its double chest partner is tried after the single one (once only).
- Needed list (`GolemHelper.getItemsNeeded`, with ore-dictionary expansion if upgrade 5). If the list is null (no filter set), it takes the first item that passes the golem's valid-target test, with a timeout pass (`getFirstItemUsingTimeout`). Otherwise it goes through the needed items in order and extracts up to the carry space from the chest, honouring ore-dictionary, damage and NBT toggles.
- On success: carries the stack, sets the chest-open count to 5 ticks (`Config.golemChestInteract` also fires the chest open event), records the chest, returns true.
- Same as partG2's home take note, which covers cores 1 and 8. This section adds the exact steps above.

### 1e. Home take sorting (core 10, priority 4; `inventory/AIHomeTakeSorting`, lines 15-155)
- Same start test as home take, but it only checks whether the chest holds a needed item (non-destructive extract, `doRemove` false). It does not pick anything up on its own. Its start (`func_75249_e`, lines 100-154, not fully read) then moves the item to the sorting target.
- Unverified: the start path for sorting (lines 100-154) and the sorting target search, which belongs to partG2's sorting place and sorting goto notes.

### 1f. Return home (priority 6, `misc/AIReturnHome`, lines 10-95)
- Start test: pathing delay counts down by 1 each tick; if it is 0 and the golem is at least 3 blocks (`< 3.0` on squared distance rejects) from home centre, the task runs and the target is home centre (+0.5).
- Stuck check every tick: a counter counts down from 0 (`count--`); when it reaches 0 and the golem's tile is the same as the last recorded tile, a random spot within 2 blocks is picked (`RandomPositionGenerator`, radius 2, vertical 1) and the golem walks there. The counter is reset to 20 when a new spot is chosen.
- Path failure: the pathing delay is set to the current increment (starts 5 ticks), and the increment rises by 5 each failure up to 50. A successful path resets the increment to 5.
- Unverified: the exact condition set on `prevX/prevY/prevZ` updates (lines 54-78, mid-section cut off).

### 1g. Misc AIs not used by golems
- `misc/AIWander` (lines 8-57): the wander task of `EntityWatcher` and other monsters, not a golem task. Not in scope for golems.
- `misc/AIAltarFocus`, `AIConvertGrass`, `AIDoorInteract`, `AIOpenDoor`: open door (priority 5) and convert grass are the only golem-relevant ones; open door numbers not read in this pass (unverified).
- `combat/*` (attack on collide, dart attack, hurt-by-target, nearest target, long range attack, butcher target, creeper swell): combat numbers are in partG section 7, the rest of combat is not golem AI.

Unverified in section 1: harvest logs' `findLog` range, fish `findWater` range, and the upgrade 0 fish loot tables; home take sorting start path (lines 100-154); return home stuck-tile update lines 54-78; open door numbers.

## 2. Eldritch golem, wisp, orbs, cultist models

Units: model pixels (1/16 block). "from" is the box origin relative to the part's pivot, as the code gives it. Pivot is the part's rotation point (the code's `setRotationPoint`). Texture offset is the (u,v) origin of the box's unwrapped faces.

### 2a. Eldritch golem (`ModelEldritchGolem`, extends ModelBase, not a biped; `RenderEldritchGolem`)
- Texture set in the constructor: texture width 128, height 64. The skin file on disk is 256 x 128 (see section 3). Unverified: whether the mismatch makes the UVs address only the top-left quarter of the file. Recommendation: use the skin file at its real size and keep the UV numbers below.
- Render scale: the living-entity pre-render applies 2.15 on all axes; the boss bar is shown for it.
- Parts (box from, size, texture offset, pivot):
  - Head: box (-3.5, -6, -2.5) size 7 x 7 x 5, offset (47,12), pivot (0, 4.5, -3.8). A second head, Head2, is box (-2, -2, -2) size 4 x 4 x 4, offset (26,16), pivot (0, 0, -5). The second head is drawn instead of the first when the golem is headless.
  - Torso: box (-5, 2.5, -3) size 10 x 10 x 6, offset (34,45), pivot (0, 0, -2.5).
  - Arm right: box (-3.5, 1.5, -2) size 4 x 13 x 5, offset (78,32), pivot (-5, 3, -2). Arm left: box (-0.5, 1.5, -2) size 4 x 13 x 5, offset (78,32), pivot (5, 3, -2).
  - Shoulder plates (right side): ShoulderR (-4.3, -1, -3) 4 x 5 x 7 offset (0,0); ShoulderR0 (-4.5, -1.5, -2.5) 5 x 6 x 6 offset (56,31); ShoulderR1 (-3.3, 4, -2.5) 1 x 2 x 6 offset (0,23); ShoulderR2 (-2.3, 4, -3) 2 x 3 x 7 offset (0,12). Left side: ShoulderL (0.3, -1, -3) 4 x 5 x 7 offset (0,0); ShoulderL0 (-0.5, -1.5, -2.5) 5 x 6 x 6 offset (56,31); ShoulderL1 (2.3, 4, -2.5) 1 x 2 x 6 offset (0,23); ShoulderL2 (0.3, 4, -3) 2 x 3 x 7 offset (0,12).
  - Waist and back panel, each side: WaistR1 (-3, -0.5, -2.5) 5 x 3 x 5 offset (96,14); WaistR2 (-3, 2.5, -2.5) 1 x 4 x 5 offset (116,13); WaistR3 (-2, 2.5, -2.5) 2 x 3 x 5 offset (114,5); BackpanelR1 (0, 2.5, -2.5) 2 x 2 x 5 offset (96,7). Left side is the same with the x values mirrored at pivot x = +2.
  - Legs: LegR box (-2.5, 2.5, -2) size 4 x 9 x 4 offset (79,19), pivot (-2, 12.5, 0). LegL box (-1.5, 2.5, -2) size 4 x 9 x 4, offset (79,19), pivot (2, 12.5, 0).
  - Cloth: Frontcloth0 (-3, 3.2, -3.5) 6 x 10 x 1 offset (114,52); Frontcloth1 (-1, 1.5, -3.5) 6 x 6 x 1 offset (114,39), pivot (-2, 12, 0); Frontcloth2 (-1, 8.5, -1.5) 6 x 3 x 1 offset (114,47), pivot (-2, 11, 0).
  - Cloak: Cloak1 (-5, 1.5, 4) 10 x 12 x 1 offset (0,47); Cloak2 (-5, 13.5, 1.7) 10 x 4 x 1 offset (0,59); Cloak3 (-5, 17.5, -0.8) 10 x 4 x 1 offset (0,37); CloakCL (3, 0.5, 2) 2 x 1 x 3 and CloakCR (-5, 0.5, 2) 2 x 1 x 3, both offset (0,43). Cloak parts pivot at (0, 0, -2.5).
  - Collar: CollarL (3.5, -0.5, -7) 1 x 4 x 10 offset (75,50); CollarR (-4.5, -0.5, -7) 1 x 4 x 10 offset (67,50); CollarB (-3.5, -0.5, 2) 7 x 4 x 1 offset (77,59); CollarF (-3.5, -0.5, -7) 7 x 4 x 1 offset (77,59); CollarBlack (-3.5, 0, -6) 7 x 1 x 8 offset (22,0).
- Animation (`setRotationAngles`, and the walk pass `func_78088_a`, which calls it):
  - Head: when a spawn timer is running, the head pitch is spawnTimer / 2 in radians and yaw 0. Otherwise the head yaw is look yaw / 4 and pitch is look pitch / 2 (radians from degrees); the second head (headless) takes full yaw and pitch.
  - Legs: LegR pitch = cos(walk x 0.4662) x 1.4 x swing; LegL is the same with a half-cycle offset (pi). Not a vanilla biped walk (different frequency and amplitude).
  - Arms: while an attack timer runs (value i), both arms go to -2 rad + 1.5 x |i - partial| over a window of 10 ticks. Otherwise arm pitch = cos(walk x 0.4 +/- pi) x 2 x swing x 0.5, arms in opposite phase.
  - Cloth and cloak: a shared value c = min of the two leg swings (scaled by 1.4 x swing). Frontcloth1 pitch = c - 0.1047 rad (6 deg), Frontcloth2 pitch = c - 0.3316 rad (19 deg). Cloak1 pitch = -c/3 + 0.1396 rad (8 deg), Cloak2 = -c/3 + 0.3069 rad (17.6 deg), Cloak3 = -c/3 + 0.4466 rad (25.6 deg). The hem swings with the legs.
- Not vanilla biped: the model extends `ModelBase` with its own parts, so a port should not reuse the player model.

### 2b. Wisp (`RenderWisp`, extends Render; no model class)
- No mesh. The wisp is drawn as billboarded quads (a camera-facing sprite) and a glow, using `textures/misc/wisp.png` (256 x 256) for the core and the shared particle sheet for the glow. Size comes from `UtilsFX.getTextureSize("textures/misc/wisp.png", 64)`, so the quad size is read from that texture.
- Animation: none in a model sense; the quad size and colour follow the wisp's own counters. Unverified: the exact size formula (inside the draw method, not read).

### 2c. Orbs (no model; Render classes with billboard sprites)
- Aspect orb (`RenderAspectOrb`): draws with the particle sheet (`ParticleEngine.particleTexture`), scale f11 from the orb's age/bob.
- Eldritch orb (`RenderEldritchOrb`): particle sheet, scale 1.0.
- Primal orb (`RenderPrimalOrb`): particle sheet, scale 0.5.
- Electric orb (`RenderElectricOrb`): particle sheet, scale 1 + bob (a small sine bob).
- Explosive orb (`RenderExplosiveOrb`): second particle sheet (`particleTexture2`), scale 0.7.
- No box models and no pivots for any orb. A port should draw these as sprites, not meshes.

### 2d. Cultist (`RenderCultist`, extends RenderBiped)
- Model: vanilla `ModelBiped` (the standard player-style biped), shadow size 0.5, skin `textures/models/cultist.png` (64 x 32, the vanilla 64 x 32 skin layout).
- Animation: vanilla biped animation (the base class). No custom parts.
- Armour and leader variants use their own armour textures (`cultist_leader_armor.png`, `cultist_plate_armor.png`, `cultist_robe_armor.png`, `cultistboots.png`), not read in this pass.

Unverified in section 2: wisp quad size formula; orb bob and size formulas (the draw methods were not fully read); cultist armour layer boxes; whether the eldritch golem texture mismatch (section 3) is a real UV bug.

## 3. Creature renderers: textures and image sizes

Sizes are the PNG header size on disk (`assets/thaumcraft/textures/models/` unless noted). Renderer and model texture binds are from the client code.

| Renderer or model | Texture file | Size (px) | Notes |
|---|---|---|---|
| `RenderGolemBase` (golem body, all cores) | `golem_stone.png`, `golem_wood.png`, `golem_straw.png`, `golem_clay.png`, `golem_flesh.png`, `golem_iron.png`, `golem_tallow.png`, `golem_thaumium.png` | 128 x 128 each | One skin per golem material; the material picks the skin. |
| `RenderGolemBase` accessories | `golem_decoration.png` | 128 x 128 | Decoration parts (`ModelGolemAccessories`). |
| Golem damage overlay | `golem_damage.png` | 256 x 256 | Cracks shown at low health; not read in this pass. |
| `RenderEldritchGolem` | `eldritch_golem.png` | 256 x 128 | Code sets texture size 128 x 64 (see section 2a). |
| `RenderEldritchGuardian` | `eldritch_guardian.png`, `eldritch_warden.png` | 256 x 128 each | Two skins, the second is the warden overlay. |
| `RenderEldritchCrab` | `crab.png`, `craboverlay.png` | 256 x 128 each | Base skin and overlay. |
| `RenderCultist` | `cultist.png` | 64 x 32 | Vanilla biped skin. |
| Cultist armour (not rendered by `RenderCultist` directly) | `cultist_leader_armor.png`, `cultist_plate_armor.png`, `cultist_robe_armor.png` | robe 256 x 128 (others not read) | Armour layers. |
| `RenderTravelingTrunk` | `trunk.png`, `trunkangry.png` | 64 x 64 each | Normal and angry (guard mode) skins. |
| `RenderTaintSpore` | `taint_spore.png` | 64 x 64 | Shared with the swarmer. |
| `RenderTaintSporeSwarmer` | `taint_spore.png` | 64 x 64 | Same file as the spore. |
| `RenderFireBat` | `firebat.png`, `vampirebat.png` | 64 x 64 each | Fire bat, and the vanilla-bat-like variant. |
| `RenderWisp` | `textures/misc/wisp.png` (`assets/thaumcraft/textures/misc/`) | 256 x 256 | Billboard sprite, not a model skin. |
| Orbs (`RenderAspectOrb`, `RenderEldritchOrb`, `RenderPrimalOrb`, `RenderElectricOrb`, `RenderExplosiveOrb`) | shared particle sheet (`ParticleEngine.particleTexture`, and `particleTexture2` for the explosive orb) | not read | Sprite cells, no own file. |
| Eldritch cube (`eldritch_cube.png`, present on disk) | `eldritch_cube.png` | 64 x 64 | Not bound by the creature renderers read; listed for completeness. |

Oddities: the eldritch golem skin is 2x the UV space the code declares (section 2a). The fire bat's second texture (`vampirebat.png`) is a vanilla-style bat skin. The taint spore and swarmer share one file, so the port needs one sheet for both.

## 4. Gen2x2 room, TeleporterThaumcraft landing spot, GenCommon wall table

Files: `thaumcraft/common/lib/world/dim/Gen2x2.java` (`generateUpperLeft` read, lines 8-64; the other three quadrants were not read), `TeleporterThaumcraft.java` (lines 44-103), `GenCommon.java` (`generateConnections`, lines 340-414; `PAT_CONNECT` table not read).

### 4a. Gen2x2 room (upper-left quadrant, cell origin x = cx x 16, z = cz x 16)
- Block codes are the GenCommon constants: 1 bedrock, 2 stone, 8 void, 10/11 stair directional (normal/inverted), 18 rock, 19 stone no-spawn.
- Floor and ceiling: y-1 bedrock, y void, y+1 no-spawn stone over the 14 x 14 footprint (a and b 2..15); y+13 bedrock, y+12 void, y+11 stone.
- Outer wall: bedrock on the two outer edges (a == 1 or b == 1) for 13 layers (y to y+12), over a 15 x 15 footprint.
- Inner wall: void on the lines a == 2 or b == 2, layers y+1 to y+11, with openings: on the west line the wall is open for b 5..11 below y+10; on the north line open for a 5..11 below y+10 (the `cell.west` and `cell.north` flags decide whether that opening exists).
- Rock on the lines a == 3 or b == 3, layers y+2 to y+10.
- Stairs: directional stair blocks at row y+2 (type 10) and y+10 (type 11) along x = 4..15 (facing north), and along z = 4..15 (facing west). These make a stair run around the inside of the room.
- Then `generateConnections(..., depth 3, justthetip true)` adds the wall connectors on each open face (section 4c).
- Unverified: the other three quadrants (`generateUpperRight`, `generateLowerLeft`, `generateLowerRight`) and the spawn offsets for a room.

### 4b. TeleporterThaumcraft landing spot (`func_77184_b`)
- Search: a square of radius 128 blocks around the entity (x and z), and every y from the world height down to 0. The nearest block of the eldritch portal type wins (squared distance to the entity centre). Chunk key is chunk x, chunk z and dimension id; the result is cached per key with the portal position and the world time it was seen.
- Cached hit: skips the search and uses the cached position (distance set to 0, so it is treated as a found portal).
- Landing: x = portal x + 0.5 plus or minus 1 (random sign), y = portal y (the portal block's own y), z = portal z + 0.5 plus or minus 1 (random sign). The entity's velocity is zeroed and its yaw and pitch are kept.
- No portal found: returns false; no portal is created and no platform is built here.
- Unverified: the cache expiry (`func_85189_a` removes keys; its caller was not read).

### 4c. GenCommon wall connections (`generateConnections`)
- Runs on each open face of a cell (north, south, east, west flags), for depth d from 0 to the given depth (3 for the room).
- Each face places an 11 x 11 pattern (`PAT_CONNECT[h][w]`, h and w 0..10) through a 16-block cell, anchored at x+3 (w) and y+10 (h, going down). Depth d moves the layer inward from the cell edge (north: z+d, south: z+16-d, east: x+16-d, west: x+d).
- Without `justthetip`, every layer from d = 0 to the depth writes all 11 x 11 cells.
- With `justthetip` on: depth-1 writes only the inner 10 x 10 (w and h 1..9), and the deepest layer writes only the inner 7 x 7 (w and h 2..8). On the deepest layer, pattern value 8 (void) is skipped so the tip keeps its interior air.
- Placement goes through `placeBlock` with the face's facing, so stairs and similar blocks get the right facing.
- Unverified: the content of `PAT_CONNECT` (the 11 x 11 table of block codes); `placeBlock` (lines 55-259) and the codes it maps to real blocks were not read.

## Oddities and bugs

- Eldritch golem skin: the code's texture size (128 x 64) does not match the 256 x 128 file. Recommendation: keep the UV numbers and confirm in-game, or scale UVs by 2 when the skin is loaded.
- Harvest crops: the item-drop reach uses 6 blocks while the work reach is 2 blocks. Recommendation: keep both as written.
- Fish quality is a sum of small constants (3e-5, 1.5e-5), so a golem with no sky over water can still fish with a tiny chance. Recommendation: keep the numbers; they are easy to tune in one place.
- Home take and home take sorting both start with the same test, but the sorting one does not pick up items on its own. Recommendation: keep the two tasks separate in the port.
- Return home counts a stuck golem with a random 2-block nudge. Recommendation: keep it, with a seeded RNG per entity (as in partG).

Unverified in this part: AIHarvestLogs `findLog`, AIFish `findWater` range and the junk and rare fish loot pools, AIHomeTakeSorting start path (lines 100-154), AIReturnHome stuck-tile update (lines 54-78), AIOpenDoor, wisp size formula, orb draw formulas, cultist armour boxes, Gen2x2, TeleporterThaumcraft, GenCommon.
