# OpenBlocks: group `maps` (part maps)

The height map projector (block, screen, light, hologram), the empty map and the height map items, the cartographer (item and flying entity), the map data (how heights and colours are read, stored, sent) and the recipes of all of them. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Vanilla names are in `planning/mods/openblocks.names.md`; `field_151061_bv` is `ender_eye` there.

Registry: `OpenBlocks.java:523` projector (`@RegisterBlock`, tile entity `TileEntityProjector`), `:586` height_map, `:588` empty_map, `:590` cartographer, `:347` the cartographer's entity (id 705). Recipes: `Config.java:583-596` (projector), `:762-773` (empty map, with the two map recipes and their `RecipeSorter` lines `:764-769`), `:775-777` (cartographer). Settings: `Config.java:262-265` (cartographer), `:288-309` (projector); base's table has the defaults. The map update tick is `common/ServerTickHandler.java:12-33` (listed under base's "For the other groups").

Map materials used here (base's, see `## For base`): `map_memory` (empty map recipe, resize recipe), `map_controller` (empty map recipe), `assistant_base` (cartographer recipe).

## Corrections to the map outline

- The outline's "2 map recipes" are `MapCloneRecipe` and `MapResizeRecipe`. The projector recipes, the empty map recipe and the cartographer recipe are in `Config.register`; they belong to this group too and are written below.
- The outline's cartographer tracking "8" is right: `EntityRegistry.registerModEntity(..., 705, ..., 64, 8, true)`: range 64 blocks, update frequency 8, velocity updates on.
- `EntityViewportController` (`client/entity`) is not referenced by any other class in the decompile (`java-find`): it is not ported (no block, item or feature uses it).
- `Config.litWhenDisplayingMap` (`lightUpWhenWorking`, default true) is never read: `BlockProjector.getLightValue` lights the block by its active bit only. See Hazards.
- `ItemHeightMap` sets no creative tab and its creative list is empty: a height map is never in the creative tab. Only the empty map and the cartographer are listed there.
- `AdapterProjector` (`integration`) is a ComputerCraft adapter: left out with the integration group.

## The projector (block, tile entity, screen, hologram)

### projector (block)
- Class `BlockProjector` (extends `OpenBlock`, which is not ported: the port's block is its own). Registry name `projector`, tile entity `TileEntityProjector`.
- Material iron (`field_151573_f`). Hardness not set in the class: the `OpenBlock` default applies (hardness 1.0, stone step sound, `planning/mods/openblocks.names.md` facts). Breaking drops the tile entity's inventory (the one map slot; `OpenBlock` rule).
- Shape: a half-height block: box 0,0,0 to 1,0.5,1 (`setBlockBounds` at `:27`). Not opaque, not a normal cube, not rendered as a normal block (`func_149662_c`, `func_149637_q`, `func_149686_d` all false). Render: custom, `setRenderMode(BOTH)`; render pass 1 (`func_149701_w` returns 1); `canRenderInPass` true for every pass. The vanilla names of `func_149750_m` and `func_149637_q` are not in the names file (not checked; behaviour as written: not a cube, not opaque).
- Textures: north, south, east and west faces `stone_slab_side`; top and bottom `stone_slab_top` (the block's default icon). Today these are `minecraft:block/smooth_stone_slab_side` and `minecraft:block/smooth_stone`. Cone sprite `openblocks:projector_cone`, or `openblocks:projector_cone_grid` when `renderHoloGrid` is on.
- Meta: bit 0 is "active" (the tile entity's map id is 0 or more). No other meta bits. The rotation is not in the meta.
- Light: `getLightValue` = `clamp(projectorLightLevelValue, 0, 15)` when active, 0 when not. Default `projectorLightLevelValue` 10. The light depends on the active state only (see the `litWhenDisplayingMap` correction).
- Redstone: none. Sounds and particles: none in these classes.
- Right click opens the screen (`canOpenGui` true, server and client screens below).

### projector cone (pass 1, the hologram's light beam)
- Drawn by `BlockProjectorRenderer.renderWorldBlock` in render pass 1 only, when `renderHoloCone` is on (default true) and the active bit is set. Pass 0 draws the slab (standard block render).
- Origin: the block's centre x and z, at local height 0.5 (the slab top) rising to 1.5. Four faces (north, west, south, east), each two quads (the `renderXFace` functions). Per face: the bottom edge sits 0.25 in from the block's side (z = 0.25 for north, x = 0.25 for west, z = 0.75 for south, x = 0.75 for east) and spans `CONE_BEGIN` to `CONE_END`; the top edge sits on the block's side (z = 0 for north) and spans 0 to 1 at local height 1.0 (1 block above the slab top).
- `CONE_BEGIN` and `CONE_END`: 0.25 and 0.75 when the grid is off (a 0.5 wide bottom edge); 0.0 and 1.0 when the grid is on (a 1.0 wide bottom edge, the grid texture).
- UV: the cone sprite's minU, minV, maxU, maxV. The top edge (local height 1.0) uses (maxU,minV),(minU,minV); the bottom edge uses (maxU,maxV),(minU,maxV).
- Brightness: when `coneBrightness` is not -1 it is clamped to 0..255 and used for the cone; at -1 the world brightness of the position is used (the Java: light blue in day, dark blue at night). `coneBrightness` default -1.
- Drawn at the block's position (`tex.setTranslation(x, y + 0.5, z)`), then the translation is undone.

### projector (tile entity)
- Class `TileEntityProjector` (`SyncedTileEntity`, `IHasGui`, `IInventoryProvider`, `ISyncListener`, `IRotatable`). `canUpdate` false: no tick.
- Inventory: one slot (`"openblocks.projector"`, size 1, stack limit 1). It accepts only an `ItemHeightMap` or an `ItemEmptyMap` (`isItemValidForSlot`).
- Slot changes (server only, `onInventoryChanged`): a count-1 height map sets the map id to the stack's damage (the map id); a count-1 empty map is replaced in the slot by `ItemEmptyMap.upgradeToMap` (a new map id; see items); anything else sets the id to -1. Then `sync()`, the block's active bit is set to (id >= 0), and if the bit changed the block is re-set and light-updated (`setBlockMetadataWithNotify` and the light refresh call; name not checked).
- Synced fields: `rotation` (a byte, 0 by default; `rotate(delta)` sets `(rotation + delta) & 3`, then `sync()`) and `mapId` (an int, -1 by default). Whether the save keeps the sync fields is not checked: the tile entity's own NBT writes only the inventory (`writeToNBT` calls `inventory.writeToNBT`). See Hazards.
- `onSync`: when the map id changes to 0 or more and the map is empty on this client, `MapDataManager.requestMapData` asks the server for it.
- `getMap()`: the map record for the id, or null with no world or a negative id.
- `markMapDirty()`: `MapDataManager.instance.markDataUpdated(world, id)`, with the guard noted under Hazards.
- Render bounding box: 1 x 5 x 1 blocks above the block (the hologram height).
- Render passes: `shouldRenderInPass` true for passes 0 and 1.

### projector (screen): `GuiProjector` and `ContainerProjector`
- Screen 176 x 234 px, texture `openblocks:textures/gui/projector.png`. Player inventory at (8,152) (`addPlayerInventorySlots`).
- One restricted slot at (79,130): a height map or an empty map, one item. `getMapId` is the height map's damage, or null.
- Two buttons 13 x 13 px: left at (7,130) from sheet (176,0); right at (152,130) from sheet (189,0), drawn with width -13 (mirrored). A click calls `rotate(-1)` and `rotate(+1)` (the `IRotatable` remote call to the server). Each click turns the hologram 90 degrees (`rotation()` times 90 about Y).
- View: a 160 x 138 px rectangle at (left+8, top+8), cleared to black with a depth trick. The map is drawn only when the id is not null and the record is valid (not a stub).
- Map centre on screen: (left+88, top+77). Scale: 90 px per block (`scale` = 90). The view is a trackball (`TrackballWrapper(1, 150)`): it starts from the player's view yaw on the first frame, and again on a middle mouse press; the mouse drag turns it.
- Height marker `mapHeight`: starts at 2.0, changes by mouse wheel / 1000 per wheel unit, clamped to -5.0 .. 10.0. The guide draws five green square outlines at heights 0 to 4 and a red outline at `mapHeight` (a guide, not a clip).

### projector (hologram: `HeightMapRenderer`)
- Client only. One cache entry per map id (`MapRenderData`), created on first draw and never removed. The entry rebuilds when the record object changes (identity hash differs from the last drawn object).
- Build: for layer 0 (terrain) then layer 1 (liquid), each pixel with colour id not 0: its height h (the port: 0 to 319 in 16 bits; the Java: an unsigned byte) selects a plane `levels[h]` (a 64 x 64 int array, allocated on first use); the pixel gets the MapColor's RGB with alpha `layer.alpha << 24`. Terrain alpha -1 is opaque; liquid alpha -128 gives 0x80 alpha. Where terrain and liquid both sit on the same height and pixel, the liquid (layer 1) wins.
- One plane per height that has any pixel: an XZ quad from (0, h/64, 0) to (1, h/64, 1) (`PLANE_HEIGHT` 0.015625 per height unit). A height of 255 is 3.98 blocks up. Texture: one 64 x 64 cell of a `DynamicTextureAtlas` per plane (`atlas` cell size 64); pixel column = map X, pixel row = map Y (the cell's U runs with world x, V with world z). The atlas capacity is not checked (the number of planes can reach 256).
- The display list is compiled once per rebuild (GL list, `GL_COMPILE`, lighting off, culling off, blending on, white vertex colour). Draw: bind the atlas and call the list.
- Placement in the projector: the map is drawn at local y + 1.0 (translate 0,1,0) in pass 1 and later, inside the block's rotation (90 degrees x rotation, about Y) and its 0.5 centring.
- Memory: see Hazards (the cache and its GL objects are never freed).

### projector (model and animation): `ModelProjector` and `TileEntityProjectorRenderer`
- Texture `openblocks:textures/models/projector.png`, texture size 32 x 32. Model units are 1/16 block.
- `base1`: plate 8 x 1 x 8 px at (-4,0,-4), pivot (4,0,4) px. Four arms (`makeOuterArm`): each 1 x 5 x 1 px at (-0.5,-0.5,-0.5), pivot (posX, 1, posZ) with posX and posZ in +-3 px, yaw +-45 degrees (`DEG_45`), texture offsets (4i, 14).
- `base2`: plate 4 x 1 x 4 px at pivot (4,0,4), with four posts 1 x 2 x 1 px at the plate's corners (offsets (0,20), (4,20), (8,20), (12,20)).
- Renderer: translate (x+0.5, y, z+0.5), rotate 90 x rotation about Y, translate (-0.5, 0, -0.5). Then the model at (0.25, 0.5, 0.25).
- Animation, when the map id is 0 or more (active): `base1` yaw = ticks x 0.01 rad, `base2` yaw = ticks x 0.3 rad, arm angle = 0.25 x sin(ticks x 0.005) + 0.25 rad (0 to 0.5). Ticks are the world's tick count (`OpenMods.proxy.getTicks`). Not active: all zero.

## The empty map and the height map (items)

### empty_map (item)
- Class `ItemEmptyMap`. Tab `tabOpenBlocks`. Stack size not set (the vanilla default; not checked). No subtypes; the meta is 0 and the data is the NBT tag `Scale` (a byte, 0 to 4).
- Creative list: four stacks, scales 0, 1, 2, 3 (`MAX_SCALE` 4 is not used by the list).
- Tooltip (client): `Scale: 1:N` with N = 2 to the power of `Scale` (1, 2, 4 or 8 for the creative entries).
- Upgrade (`upgradeToMap(world, stack)`): `MapDataManager.createNewMap(world, scale)` makes a new map id, and the result is a `height_map` stack (count 1) with damage = the new id. Happens in the projector slot and when the cartographer takes the empty map in.
- Recipes: see Recipes.

### height_map (item)
- Class `ItemHeightMap`. No tab (not in the creative tab). Subtypes on; max damage 0 (no durability). The damage is the map id (`map id = stack.damage`). Stack size not set (the vanilla default; not checked).
- Tooltip (client): when the record is valid: `Center X: %d`, `Center Z: %d` (the record's chunk-aligned centre, in blocks) and `Scale: 1:N` with N = 2 to the power of the record's scale. When the record is empty (no record on this client): `MapDataManager.requestMapData` for its id (the request is made only then; the stub that follows stops repeats).
- Recipes: the map clone recipe makes two of them from one (see Recipes).

### The map record (`HeightMapData`, the world's saved data)
- Saved as one world data entry named `height_map_<id>` (`getMapName`). The id comes from the world's unique id counter for `height_map` (`createNewMap`).
- Fields: `layers` (an array; 2 after `resetMap`, 0 right after `createNewMap`), `dimension` (int), `centerX` and `centerZ` (ints, chunk aligned: `x >> 4 << 4`), `scale` (a byte, 0 to 4).
- Layer: `alpha` (a byte: -1 for the terrain, -128 for the liquid), `heightMap` (the Java: byte[4096], 0 to 255 unsigned; the port: 4096 heights of 16 bits, 0 to 319), `colorMap` (byte[4096], a MapColor id 0 to 61; 0 means nothing there).
- Pixel index = 64 x row + column: row = map Y (world z direction), column = map X (world x direction).
- NBT: `Dimension`, `CenterX`, `CenterZ`, `Scale`, `Layers` (a list of compounds: `Alpha`, `Height` and `Color` as byte arrays).
- Stream (network): int dimension, int centerX, int centerZ, byte scale, VLI layer count, then per layer: byte alpha, 4096 heights, 4096 colour bytes. In the Java one layer is 8193 bytes and a map 16,400 raw; in the port, with 16-bit heights, 12,289 and 24,592 (sent compressed; the compressed size is not checked).
- Record states: VALID (a real record, `isValid` true); STUB (the client's placeholder after a request, `isValid` false, `isEmpty` false); EMPTY (no record: the shared `HeightMapData.EMPTY`, `isEmpty` true); INVALID (a negative id: the shared `HeightMapData.INVALID`, `isValid` false, `isEmpty` false).

### Map size and scale (all numbers)
- Scale s, 0 to 4. Blocks per pixel: 2^s (1, 2, 4, 8, 16). Pixels per chunk: 16 / 2^s (16, 8, 4, 2, 1). Chunks per side: 4 x 2^s (4, 8, 16, 32, 64). Chunks in the map (the bits): 16, 64, 256, 1024, 4096. Blocks per side: 64 x 2^s (64, 128, 256, 512, 1024).
- Coverage: the centre is chunk aligned; the map covers from centre - 32 x 2^s to centre + 32 x 2^s - 1 on x and on z. The map is always 64 x 64 pixels, whatever the scale.
- Scale up: only an empty map (the resize recipe, up to 4). A height map keeps its scale; a resized empty map becomes a new height map (a new id) when upgraded.

## Map data: how it is read, stored and sent

### The builder (`MapDataBuilder`)
- Created per map id. `loadMap` reads the record (resume). `resetMap(world, x, z)` (start): the centre is `x >> 4 << 4`, `z >> 4 << 4`; `dimension` = the world's dimension id; `layers` becomes 2 if it is not 2 (new arrays where missing); terrain alpha -1; liquid alpha -128; the record is marked dirty. Old colour and height bytes are kept (they are overwritten chunk by chunk).
- `size()` = 4 x 2^s chunks per side (4, 8, 16, 32, 64). `neededBits()` = size squared. `resizeIfNeeded` resizes the progress bit set when it is too small; `resize` always resizes it to the needed bits.
- `createJobs(bits)`: the chunks of the map in order (chunk x outer, chunk z inner), bit number i = chunk index. Every chunk whose bit is not set becomes a job, with its pixel corner (mapMinX, mapMinY).
- Job choice (`doNextChunk`): all jobs are sorted by squared distance to the cartographer's (x, z); the first job whose chunk exists in the world (`chunk exists`) is mapped (the chunk is then loaded with `provideChunk`). When no chunk exists, nothing happens. The distance is measured in blocks, from the middle of the chunk (`getCenterXPos`, `getCenterZPosition`): the nearest chunk is drawn first.
- Mapping one chunk (`ChunkJob.mapChunk`): for each pixel of the chunk (pixelsPerChunk squared), the `BlockCount.average` of the blocks under the pixel (2^s by 2^s columns, from the chunk's block corner), then `colorMap` and `heightMap` are written for the terrain layer (ground) and the liquid layer, and the record is marked dirty.
- Column scan (`BlockCount.average`), for each column of the pixel, from the world's top (the Java: y 255) down to its bottom (a height below 0 is kept as 0):
  - A block is valid when it is not air, its material's MapColor id is not 0, and it is not in the map blacklist (`Config.mapBlacklist`, default `Natura:Cloud`; entries `mod:block`, read on first use; a bad entry logs a warning, a missing block is a warning, reconfig clears the cache).
  - Ground: the first valid non-liquid block from the top. Its y is the height, its colour is its MapColor (from the block's metadata at that y).
  - Liquid: the first valid liquid block from the top, recorded only when it is above the ground (the scan stops at the ground). With no ground the scan runs to y 0.
  - Ground colour: the most common colour among the pixel's columns (ties go to the lower colour id). Ground height: the sum of the ground heights divided by the column count (2^s squared, integer division); columns with no ground add 0 but count.
  - Liquid colour: only when more than half of the columns (count > 2^s squared / 2) have liquid: the most common liquid colour; liquid height: the sum of the liquid heights over those columns divided by their count. Otherwise the liquid colour and height stay 0.
- Heights: 16 bits in the port, below 0 as 0 (the Java casts to a byte).
- Speed: one chunk per cartographer job (see the cartographer). Cost per chunk is not measured.

### The manager (`MapDataManager`, server and client)
- `getMapData(world, id)`: a negative id gives INVALID; no record gives EMPTY; else the record.
- `createNewMap(world, scale)`: a new id, a new record with that scale, marked dirty and saved.
- `markDataUpdated(world, id)`: marks the record dirty and adds the id to `mapsToUpdate` (a set, server only). Called for every chunk mapped, every reset, and the projector's marker.
- `requestMapData` (client only): sends `MapDataRequestEvent` with the id, then stores a STUB record for the id in the client's world (so the request is not repeated).
- Packets:
  - `MapDataRequestEvent` (client to server): VLI count, then VLI ids.
  - `MapDataResponseEvent` (server to the requester only, compressed): VLI count of VALID maps, then per map VLI id and the map stream. Invalid maps are skipped.
  - `MapUpdatesEvent` (server to all players): VLI count, then VLI ids.
- The send loop (`ServerTickHandler`): on each server tick start, the counter goes up; when it is above 10 (every 11th tick) and the server is running, it resets and calls `sendUpdates`: when `mapsToUpdate` is not empty, one `MapUpdatesEvent` with all its ids goes to every player, and the set is cleared. So at most one update per 11 ticks.
- The client reacts to `MapUpdatesEvent` (`onMapUpdates`): for each id it asks the server for the map (a `MapDataRequestEvent` of all those ids). The check that the map is not null never fails, so every named id is requested.
- The server answers a request (`onMapDataRequest`): every id with a record that is not EMPTY is sent; the rest are missing. Missing ids are logged (`Player %s asked for non-existent maps`) unless `alwaysReportInvalidMapRequests` is off, every missing id is below 16 and NotEnoughItems is loaded.
- The client stores each response record in its world (`onMapDataResponse`); the new object changes the renderer's identity check, so the hologram rebuilds.
- Other requests: the projector's `onSync` (the id is set and the client's record is EMPTY), and the height map tooltip (EMPTY only).
- The response is `compressed` (the compression is the engine's; ratio not checked).

## The cartographer (item and flying entity)

### cartographer (item)
- Class `ItemCartographer`. Max stack 1 (`setMaxStackSize(1)`), no durability (max damage 0), subtypes on, tab `tabOpenBlocks`. The meta is the assistant type's ordinal; the only type is `CARTOGRAPHER` (0). Creative list: one stack.
- Icon: `openblocks:assistant_cartographer` (the type's icon, base's texture).
- Use (`onItemRightClick`): in creative the stack is kept, else one is taken. On the server only, a new `EntityCartographer(world, player, stack)` is spawned in the world. Its NBT is read from the stack's tag.
- Recipe: see Recipes.

### cartographer (entity): `EntityCartographer` (extends `EntityAssistant`, which extends `EntitySmoothMove` extends `Entity`)
- Registered as entity id 705, name `Cartographer`, tracking range 64 blocks, update frequency 8, velocity updates on (`OpenBlocks.java:347`). Renderer: `EntityCartographerRenderer`; selection overlay: `EntityCartographerRenderer.Selection` (the "look at" outline, client only).
- Size: 0.2 x 0.2 blocks (`setSize`). Collidable (`canBeCollidedWith` true). No rendering on fire (client flag, name not checked).
- Spawn position (`setSpawnPosition`): the player's x + 1.0, y + the player's eye height, z.
- Owner: the player's name (`Owner` in NBT, sent in the spawn data). Found each tick by name in the world (`player_by_name`), cached weakly. No owner found: the owner is absent (see Lost).
- Damage (`attacked`, any source, server only, not already dead): drops `toItemStack()` at 0.5 blocks up (the item with the whole state: the map and progress), then dies. A second hit does nothing (dead already). Health: none (any hit kills it).
- Interact (`interact`, server only): the player must be sneaking and within 3.0 blocks. Empty hand and a map in the cartographer: the map is given to the player's hand (slot 0), the map is cleared, mapping stops (`stopMapping`). Held empty map or height map and no map in the cartographer: one is taken from the stack (count 1; the hand is cleared when empty), `mappingDimension` = the entity's dimension, `isMapping` is turned on, an empty map is upgraded to a height map (a new id), and `startMapping` runs at the chunk corner of the cartographer's position (x and z with the low 4 bits cleared). Any other case is not handled (returns false). Map records are never cleared by a pick up.

### Following and flying (`EntityAssistant` and `EntitySmoothMove`)
- Each server tick the target is set when the owner is found: x = owner x + offsetX, y = owner y + owner eye height + offsetY (0), z = owner z + offsetZ. The offsets are `(sin(-yaw), 0, cos(-yaw))` with yaw in radians from the owner's yaw, so it hovers 1 block from the owner at eye height, on the side the owner looks to (in front of them). While mapping, the yaw is a random angle (2 pi x random) that is picked every 36 ticks (`MOVE_DELAY` 35, counted down past 0), so it moves around the owner. With no owner the yaw is 0 (offset x 0, z 1), and the target is not changed.
- Smoothing (`MoveSmoother`), server values: damp 0.5, cutoff 5.0 blocks, panic 128 blocks, minimal 0.01 block. Each tick: when the distance to the target is over 128 blocks or under 0.01 block, the entity is teleported to the target and its velocity is zeroed. Otherwise the step is the target difference, capped to 5 blocks in length, times 0.5, moved with collision (so it stops at walls). Maximum speed 2.5 blocks per tick; it closes half the distance per tick when near.
- Client values (the position the client shows): damp 0.25, cutoff 1.0, panic 8.0, minimal 0.01.
- Lost (no owner in the world: logged out, another dimension, or no name match): the target is not updated, so it keeps hovering where it was last. It keeps mapping in place if it is in the mapping dimension. It is not removed.

### Mapping (`EntityCartographer.MapJobs`, `isMapping`)
- Each server tick: when the entity is in the mapping dimension, mapping is on, and the countdown (starts at 5, `MAP_JOB_DELAY`) reaches 0, `runJob(world, floor x, floor z)` maps one chunk (the job nearest to the entity) and the countdown is set to 5. The countdown only goes down in the mapping dimension.
- Progress: `bits` (one per chunk, set when mapped), `size` (chunks per side, 4 x 2^s). Synced to clients with the entity's sync map (changed fields; the sync rule is not checked).
- Time to map a map (all chunks loaded): one chunk every 6th tick (`countdownToAction-- <= 0`, then 5 again): scale 0 is 16 chunks (96 ticks), scale 1 is 64 (384 ticks), scale 2 is 256 (1,536 ticks), scale 3 is 1,024 (6,144 ticks), scale 4 is 4,096 (24,576 ticks).
- `startMapping`: a new builder reset at the centre, bits resized to the needed count, jobs for every chunk (none set), size set. `resumeMapping` (from NBT or the spawn): loads the record, resizes if needed, jobs for the chunks not set. `stopMapping`: jobs cleared, bits resized to 0, size 0: the progress is lost; the map record stays (a later start maps it again).
- `scale`: a synced int, 2 by default. It is never read or changed in the Java (not used).
- Client render (`EntityCartographerRenderer`): the body is `ModelCartographer` (texture `openblocks:textures/models/cartographer.png`, 32 x 32): the body is a cube 5 x 2 x 5 px at (-2.5,-1.5,-2.5); the base is 3 x 1 x 3 px at (-1.5, 0.5, -1.5) and two arms 1 x 4 x 1 px at (-0.5, 0.5, -2.5) and (-0.5, 0.5, 1.5). The base turns by `eyeYaw`. The eye is the vanilla ender eye (sprite 13 x 13 px, uv from 2 to 15) drawn as a flat quad of 0.1875 x 0.1875 blocks, 0.0625 thick, turned by yaw and pitch.
- Eye motion: client only. Each frame the eye moves 1/50 of the difference (modulo pi) AWAY from a random target (`eyeYaw -= diffYaw / 50`, with the difference target minus eye) (yaw and pitch from a random pick when it arrives, within 1e-4).
- Selection overlay (when the player looks at it): drawn on 9 frames of 10 (one frame in ten is skipped at random: `RANDOM.nextFloat() < 0.1`). Parts: a 0.09 x 0.09 block square at z -0.15635; a translucent cyan cone (alpha 0.125) from (0,0,-0.075) to a 0.25 x 0.25 square at z -0.3. Rotated to the viewer's side.
- Mapping view: a 64 x 64 dynamic texture, one cell per chunk (row x size + column): green (ARGB 0xFF00FF19) when the chunk is mapped, dark green (0xFF00600B) when not, drawn as a 0.16 x 0.16 block quad.
- Not mapping: a 0.25 x 0.25 block quad (texture `cartographer.png`, u 0 to 0.5, v 0.5 to 1) and the centre text `x,z` (the chunk-aligned centre): scaled to fit 12 of 16 units wide, at most 0.5.

### Lost, saved and picked up again
- Save (`writeOwnDataToNBT`): the sync map (isMapping, bits, size, scale), and when there is a map: `MapItem` (the stack's NBT) and `Dimension`. The owner is saved by `EntityAssistant` (`Owner`).
- Load: `readOwnDataFromNBT` reads the sync map first, then when a `MapItem` tag is there it reads the stack and, when mapping, resumes the job set; `mappingDimension` comes from `Dimension`.
- Drop: `toItemStack()` writes the same NBT onto the cartographer item (`writeOwnDataToNBT`). Using the item again (`ItemCartographer.onItemRightClick`) builds a new entity from that tag, so mapping resumes with the same bits. (The original's use item also writes a new stack; the item's NBT carries the map.)

## Recipes

### projector (block, two shaped recipes, `Config.java:583-596`)
- Output 1 projector in both: `grl / iri / srs` and `lrg / iri / srs` (mirror order of g and l). s = stone slab (`Blocks.field_150333_U`, any slab metadata: a shaped block ingredient, any stone slab), r = `c:dusts/redstone`, g = `c:dusts/glowstone`, i = `c:ingots/iron`, l = `c:gems/lapis`.

### empty_map (shaped, `Config.java:772`)
- Pattern ` m ` / `mcm` / ` m `: m = `map_memory` (4 of them), c = `map_controller` (1). Output: `empty_map` with `Scale` 0, count 1.

### map_clone (`MapCloneRecipe`, two slots, shapeless, `Config.java:764-765`)
- Matches when the grid holds exactly two items: one empty map and one height map. The height map's record must be valid (not EMPTY, not a stub). Both scales must be equal (the empty map's `Scale` and the record's scale). Any other item makes it not match.
- Result: a copy of the height map (same id), count 2. The empty map and the height map are used up: one empty map and one height map give two height maps sharing one record. Recipe size 2. No remainder item.
- Registered in `RecipeSorter` as shapeless, after `minecraft:shapeless`. Only when the height map item exists (always, in this group).

### map_resize (`MapResizeRecipe`, shaped 3 x 3, `Config.java:768-769`)
- Shown pattern (the recipe's JSON): ` e ` / `eme` / ` e `, e = `map_memory`, m = an empty map with scale 0; output an empty map at scale 1.
- Matches (the code, `func_77569_a`): the four corners are empty; and the middle row has `map_memory` on the left, an empty map with `Scale` below 4 in the middle, and `map_memory` on the right (the Java's loop over the rows can only succeed in the middle one, since the corners are empty). Other cells are not checked (the original's loose match; see Hazards).
- Result: a copy of the middle empty map, count 1, `Scale` = min(scale + 1, 4). A scale-4 map does not resize.
- Registered in `RecipeSorter` as shaped, after `minecraft:shaped`.

### cartographer (shapeless, `Config.java:775-777`)
- `assistant_base` (meta 0 only: `MetasGeneric.assistantBase`) + `minecraft:ender_eye` (`field_151061_bv`) -> cartographer, count 1.

## Hazards and fixes

The port follows the original except where the policy says otherwise (crashes, corruption, desyncs, leaks and dupes are fixed).

1. Crash (fix): `MapJobs.stopMapping` calls `jobs.clear()`, and `jobs` is null after a load that did not resume (`runJob` logs "STOP ABUSING CARTOGRAPHER RIGHT NOW! YOU BROKE IT!" when it finds null). Fix: `jobs` is never null (empty on load); stop is safe on any state.
2. Crash (fix): a map record that is missing (the id has no saved record) resolves to the shared EMPTY, whose `layers` array is empty. `mapChunk` then reads `layers[0]` and fails with an index error during a resume. Fix: a missing record is recreated with its two layers before mapping, or its job is dropped with a log.
3. Corruption (fix): `resetMap` and `markDataUpdated` write into the shared `HeightMapData.EMPTY` (and INVALID) when the id has no record. Those constants then carry state and the data is lost on save. Fix: never write into the shared constants; create the record.
4. Leak (fix): `HeightMapRenderer` keeps one `MapRenderData` per map id it has ever drawn, and frees its GL display lists only in `finalize` of the singleton (never run). Fix: free the display list and the atlas when the record is replaced or unloaded (chunk or world unload), and bound the cache.
5. Logic slip (no crash): `TileEntityProjector.markMapDirty` tests `world != null || mapId < 0` (the intent is `&&`). With a negative id it marks id -1 for a send. Port: mark only with a world and an id of 0 or more.
6. Mapping order: answered, no hazard. An earlier reading took the chunk's middle in blocks for its index; the nearest chunk is drawn first, as in the Java.
7. Unused setting (open question): `Config.litWhenDisplayingMap` is never read. The original lights the projector by its active bit only. Port: decided below (conductor's answers): on, the default, is the original; off, the projector gives no light.
8. Rotation (open question): the projector's `rotation` is a synced field, and its own NBT writes the inventory only. If the sync fields are not saved, the turn is lost on reload. Check the save of `SyncedTileEntity` before writing the port's save.
9. Atlas capacity (not checked): one map can have up to 256 height planes, each one atlas cell. The atlas capacity is not in the Java; the port must not fail when a map needs many cells.
10. Map resize (original's loose match, not a fix): the resize recipe checks only the corners and one column; other cells are used up by the craft and not compared to the recipe. Not a dupe (no extra output). Port: as the original, unless the reviewer asks for the strict shape.
11. Item dupes: none found. The clone recipe makes two height maps from one empty map and one height map (the design); the cartographer hands back exactly what it took; a second hit on the cartographer drops nothing (already dead).
12. Map updates to all players every 11 ticks are not per dimension or per distance: every dirty map goes to every player (the original's behaviour; bandwidth not checked).
13. Dead overlay code: `EntityViewportController` is unreferenced (not ported).

## Hooks

Each feature checked with `make hook-find` (the first match is the one named):
- Light by block state: `block_state_light_emission` (0 to 15 from the state; the projector's state bit gives 10 or 0).
- Block state at a position (the chunk scan): `level_block_state`; the fluid at a position: `level_fluid_state`; a block's map colour (0 to 61): `map_color` (block part); the air flag: `block_state_is_air`; the chunk's surface heights are not needed (the scan reads every y).
- Map ids and storage: `level_new_map` (a new vanilla map id); the record's bytes as the map's custom data, `level_set_map_custom_data` and `level_map_custom_data` (server: memory or `data/minecraft/maps/<id>.dat`; client: the synced copy). The custom data size (about 16 KB per map) is not checked: if the engine caps it, file a follow-up `horizon: ...`.
- Entity: spawn `level_spawn_entity` (`EntitySpawn`, family); move with collision `entity_move_self` (the smoother's step); teleport `entity_teleport_to` (the panic snap); damage `entity_hurt` (the death); drop the item `entity_spawn_at_location`; discard `entity_discard` (not used: the death uses the drop); player by name `player_by_name`; the sync of changed fields is the engine's (not checked).
- Use the item in the air: `use_item` (the cartographer spawns when used). Use a block with an item: `use_item_on` (the projector's slot is a screen, so `use_without_item` opens the projector's menu; the menu is `player_open_mod_menu` with `player_back_mod_menu_slots`). The projector's one slot: `item_container` is not needed (the slot is a plain slot).
- Drawing: a block entity `block_entity_submit` with `BlockEntityDrawContext` (`block`, `model_part`, `keep`, quads) for the projector's model and the hologram planes; the cone (transparent quads in pass 1): `render_level_stage` (`WorldDrawContext`, `pipeline_quads`) or a block part quad set (choose at writing time; `light` for the cone's light).
- Tooltips: `tooltip` (item part) for the height map and the empty map lines.
- Server tick: `server_tick` (listen) for the 11-tick map update; `player_tick` is not needed here.
- Engine gaps: none found for this group. Three wordings were tried for each feature that the group needs and the first matches are named above.

## For base

What base's shared files must carry (read by `base-content` and `base-textures`):

- Display names (the original's lang file, `assets/openblocks/lang/en_US.lang` in the jar: keys not read here): `projector` "Projector", `empty_map` "Empty Map", `height_map` "Height Map", `cartographer` "Cartographer". The keys are copied by `base-content`; the port's english names are the lang file's.
- Creative tab `tabOpenBlocks`: `projector`, `empty_map` (scales 0 to 3 as four stacks, `Scale` tag), `cartographer` (one stack). `height_map` is not in the tab.
- Textures in `asset-map.json`: `stone_slab_side`, `stone_slab_top` (vanilla, for the projector's faces); `openblocks:projector_cone` and `openblocks:projector_cone_grid` (the cone sprites, from the jar's `textures/blocks/`); `openblocks:textures/models/projector.png` (32 x 32); `openblocks:textures/gui/projector.png` (the 176 x 234 screen); `empty_map` and `height_map` item sprites (the texture names are the registry names: `empty_map`, `height_map`, from `RegisterItem`); `openblocks:assistant_cartographer` (the cartographer item's icon); `openblocks:textures/models/cartographer.png` (32 x 32, the body and base). The ender eye is the vanilla `minecraft:ender_eye` sprite.
- Sounds: none in this group.
- Tags: none in this group.
- The map materials (used by this group's recipes, made by base): `map_memory` (the empty map recipe, the resize recipe), `map_controller` (the empty map recipe), `assistant_base` (the cartographer recipe).
- Config: the settings of this group are in base's table: `cartographer/blockBlacklist` (`mapBlacklist`, default `["Natura:Cloud"]`), `cartographer/reportInvalidRequest` (`alwaysReportInvalidMapRequests`, false), `projector/lightUpWhenWorking` (`litWhenDisplayingMap`, true: unused in the original), `projector/renderHolographicCone` (`renderHoloCone`, true), `projector/brightness` (`coneBrightness`, -1), `projector/lightLevel` (`projectorLightLevelValue`, 10), `projector/renderHolographicGrid` (`renderHoloGrid`, false).
- The map update tick (every 11 server ticks) is this group's; it is not in base.

## Conductor's answers (they win over the open questions above)

- Hoppers and pipes: `TileEntityProjector` show their inventory to other blocks (`@IncludeInterface` on the inventory field): the projector's one slot can be filled and emptied from every side, each slot by its own rule of what it takes.
- The library's `SyncedTileEntity` writes and reads every synced field in the save: the projector's turn, a grave's text and so on are kept.
- Order of the chunks (hazard 6): the original's comparison is kept, it decides the path the cartographer is seen to fly.
- `litWhenDisplayingMap` does nothing in the original; the port gives it the meaning of its comment: off, the projector gives no light.
- Heights: today's world goes from -64 to 319. A height is kept in 16 bits; below 0 counts as 0, above 255 is kept as it is (the hologram is up to 5 blocks high instead of 4).
- Atlas: the port draws a map's height planes as quads coloured by cell or from one texture per map; no fixed number of planes.
- A map's record is the mod's own saved data by map id (not a vanilla map), sent in pieces when it is larger than a payload may be.
- Dirty maps go to every player as in the original, but only the ids; the data goes to who asks.
