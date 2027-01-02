# Twilight Forust outline, part L (slice tf-L)

Source: assets/decompiled/TwilightForest/twilightforest (Minecraft 1.4.7, Forge). Behaviour written in our own words. Field names are plain names from `planning/mods` tables; obfuscated names are not copied.

## 1. Client sky, sounds, particles, leaf texture

### Sky renderer (TFSkyRenderer, client)
- Used only when the world provider is the Twilight Forust provider. TFClientTicker sets the provider's sky renderer on the first client tick and sets the world's sky brightness to 0.0 each client tick (so the vanilla sun/moon brightness is zeroed).
- Stars: 3000 random points, from a fixed random seed 10842, drawn into a display list. Each point is kept only if its direction vector length squared is between 0.01 and 1.0 (after normalisation it is placed on a sphere of radius 100). Each star is a quad with half-size between 0.1 and 0.35 (`0.1 + random * 0.25`), made of 4 corners rotated by a random roll.
- Stars are drawn additively, colour white, alpha = 1 minus the world's rain factor (stars fade in rain). Stars are not tilted by the normal celestial angle except the celestial rotation (-90 about Y, then the real celestial angle times 360 about X).
- The sun and moon quads are set up but not drawn (the sun size variable is set to 30 and never used). No sun, no moon in this dimension.
- Sky base colour: a fixed colour (0.125, 0.1328125, 0.2890625) passed through the world's sky-colour helper. Grey-scale is applied when the in-game grey option is on (30% red, 59% green, 11% blue luma, same formula as vanilla desaturation). When the world's weather flag is set, the colour becomes r*0.2+0.04, g*0.2+0.04, b*0.6+0.1 (a bluer, darker night colour).
- Sky dome: a grid of quads 64 units wide, spanning -128..+128 (8 cells per side plus 2), at height +16 (upper dome) and -16 (lower dome, drawn with the base colour). Dome is drawn with no lighting, depth mask off.
- Void/horizon: when the player is below sea level (sea level constant of the dimension), a black box is drawn under the player (vertical from the player's Y down to 65 blocks below the cutoff), and the lower dome is shifted to the cutoff.
- Fog is enabled for the dome draw (fog mode 2912), then disabled for stars.
- Unverified: the exact world sky-colour helper output (it is a vector scaled by the world's daylight; we need the port's equivalent of "sky colour in the twilight dimension", the fixed base colour above).

### Client ticker (TFClientTicker)
- Runs on CLIENT and RENDER ticks each game tick.
- Creates the sky renderer for the Twilight provider once; forces sky brightness to 0.
- Holds a particle buffer: `addParticle` queues a particle from any thread; the next client tick passes them to the particle manager (keeps thread safety).
- Renders the boss health bar hook: empty in this version (nothing drawn).
- Draws a textured rectangle helper (zLevel -90) for GUIs; only used by GUI code, not gameplay.
- Port: keep the particle queue as a thread-safe list drained on the main thread.

### Sounds (TFSounds, client)
- Listens to the sound-load event and registers named sounds from `/twilightforest/sounds/` in the jar. Names are logical keys `mob/tf/...`.
- Sound key groups (logical key -> file):
  - cicada: cicada2, cicada3 (ogg).
  - tinybird: chirp0-2, song0-1, hurt0-1 (ogg).
  - raven: caw0-1, squawk0-1.
  - naga: hiss0-2 (hiss2 reuses hiss1 file), hurt0-2, rattle0-1.
  - redcap: redcap0-5, hurt0-3, die0-2.
  - wraith: wraith0-3.
  - kobold: growl 1-3, sniff 1, snort 1-2, hurt 1-3, die 1-3 (file names contain spaces).
  - hydra: roar0-1 (files roar3, roar4), hurt0-3 (files hurt5, hurt2, hurt6, hurt4), growl0-2 (files growl1-3), warn0 (file warn1), death0 (file death).
  - mosquito: mosquito0 (wav, file animals132.wav).
- Sound keys with the same file name in two entries (naga hiss1 used for hiss1 and hiss2) are intentional in the original; keep the same mapping.
- Size of each sound: see part 6 table (not done here).

### Particles
- EntityTFFireflyFX (firefly glow): a small billboard quad, blend additive (src 770, dst 1), alpha 0.5 base, scale = base scale times an age ramp (0 to 1 over the first 32 ticks, the factor is `age/lifetime*32` clamped to 0..1). Colour = white times the per-particle colour and the light factor, alpha 0.2 on the tessellator.
  - Life: `32 / (random*0.8+0.2)` ticks, then multiplied by the constructor scale factor f. Half-life = life/2.
  - Motion: initial velocity multiplied by 2.1. Each tick the velocity is multiplied by 0.96 (x, y, z). When the particle is not moving on X, X and Z are multiplied by 1.1 (a flutter). On the ground, X and Z get an extra 0.7 friction.
  - Brightness steps: 8 levels, rising for half-life then falling (8 steps, 0..7).
  - Texture: sprite cell from the particle atlas (16x16 grid, one cell size 1/16).
- EntityTFLargeFlameFX (large flame): base scale multiplied by 5.0 (the render size), colour starts at full white with brightness 240 max (lightmap raised by age*15*16). Life: `8/(random*0.8+0.2) + 4` ticks.
  - Size shrinks over life: scale * (1 - (age/life)^2 * 0.5).
  - Motion: x velocity 0.004 gravity-ish lift added each tick (upward drift), then 0.96 drag and 0.7 friction on ground.
  - Spawn jitter: each axis offset by up to +-0.05 (two random draws per axis).
  - Texture cell 48 (particle atlas index set in the constructor).
- EntityTFLeafRuneFX (leaf rune): size scale = 1.0 + random (1..2). Life = base + 10 ticks. Gravity: Y velocity reduced by a per-particle value `0.003 + random*0.006` every tick (falls slowly). No collision (collision flag off). Moves with its velocity each tick and drag from the base class.
- Port: keep the three particles as particle types with these numbers. Textures from the particle atlas; draw new sprites.

### Magic leaves texture animation (TextureTFMagicLeavesFX)
- Animated terrain-atlas tile for the magic leaves block. It loads two cells from the twilight terrain atlas (leaf cell and an overlay cell, both 16x16 in a 16-column atlas; cell = index % 16 and index / 16).
- Each texture tick the tick counter increases by 1 and every pixel of the leaf tile is taken from a row offset by the counter: pixel (x, y) reads overlay pixel at (x + counter) wrapped to the tile width, same row.
- Where the overlay pixel alpha is 0 the leaf pixel is used unchanged; where it is not 0 the overlay colour and alpha replace it. Result: the overlay pattern slides sideways across the leaves each tick.
- If the atlas cannot be read the animation is turned off (warning logged, texture stays static).
- Port: a 16x16 animated tile with horizontal wrap scroll 1 pixel per tick (20 ticks per second); overlay pixels with alpha 0 show the base leaf.

## Oddities and bugs (part 1)
- The sky renderer's sun/moon quads are computed and never drawn; port should not draw a sun here (matches original look).
- Sounds: hiss1 file is registered twice (hiss1 and hiss2 keys point to the same file in the original). Keep as is, or fix by pointing hiss2 at hiss2 file: recommend keeping the original mapping (behaviour parity) and noting it.
- Sound file names with spaces (kobold) need a sanitised port file name; map to snake case in the port.
- The particle base class size and texture cell are not in this slice; unverified: base class default scale (0.1 in vanilla-like code) and the exact particle atlas index used for firefly (uses atlas index from its own texture, unverified).
- Unverified: whether TFClientTicker's sky brightness of 0 is also applied to the moon phase (only sky brightness is touched).

## 2. Maps

### Storage (saved map data, per map id)
- Magic map data (TFMagicMapData, key `magicmap_<id>`): base map data (centre x, centre z, scale, dimension, 128x128 colour bytes) plus a list of feature markers. Markers are saved under NBT key `features`: first byte 18 (format marker), then 3 bytes per marker (icon index, map x, map z). Marker rotation is always 8 (no rotation). Duplicate marker positions are not added twice.
- Maze map data (TFMazeMapData, key `mazemap_<id>`): base map data plus `yCenter` (int, the layer the map was made on).
- Map ids come from the world's map counter (`magicmap` and `mazemap` keys) when made.

### Magic map (ItemTFMagicMap, MagicMap renderer)
- Created by the empty magic map: scale 4 (1 map pixel = 16 blocks, so the map covers 2048 blocks), dimension = the current world's dimension id. Centre = player's position snapped to a grid of 2048 blocks (128 * 16), rounded. Consumes one empty map; if the stack had more, the filled map goes to the player's inventory if there is room, else it drops at the player.
- Achievement on the first magic map made.
- Updates while held (active item): drawn circle radius = 512 / 16 = 32 map pixels around the player. Each tick only one column in 16 is updated (column x updated when x & 15 equals the tick counter & 15), so a full refresh takes 16 ticks. Only in the map's own dimension.
- Colour per pixel: the most common biome in the 16x16 block sub-area (each block counts 1; river and the Twilight stream biome count 3 each). The map colour is that biome's map colour. The outer ring of the circle is drawn only on a checkerboard (every other pixel). Only pixels inside the circle are changed.
- Unexplored pixel (colour byte 0): a dark grey checker, values 16 and 24 (two greys in a 1-pixel checker: `(i + row) & 1` times 8 plus 16), full alpha.
- Biome id stored in the map is the biome index plus 1 (0 means unexplored).
- Feature icons: when the most common biome in the sub-area is the Twilight major feature biome and the pixel is inside the circle, the nearest feature of that area is added as a marker (feature id = icon index). Markers are drawn from the map icon atlas `twilightforest/mapicons.png`: 4x4 grid of 16 icons, the icon index is column = index % 4, row = index / 4. Each marker is 8 map pixels wide (scale 4 times 2 half sizes), drawn at the marker's map position, above the map (z offset -0.02). Plain vanilla map icons (`misc/mapicons.png`) are drawn below them (z -0.04) for the player marker.
- The renderer draws the 128x128 map in ARGB, blended over the hand (first-person map).
- Map item renderer: only for the magic map item, first person map render type.
- Old update path (updateMapDataOld) uses a chunk height scan; it is not called by the current item code. Not ported.

### Maze map and ore map (ItemTFMazeMap, mapOres flag)
- Two items use the same class: maze map (mapOres false) and ore map (mapOres true). The map key is `mazemap_<id>` for both. Same renderer.
- Empty maze map (ItemTFEmptyMazeMap): scale 0 (1 pixel = 1 block, map covers 128x128 blocks). Centre = player's position snapped to a 128 grid, then +10 blocks in X and Z. yCenter = the player's current Y. Consumes one empty map. Achievement for maze map and ore map respectively.
- Update while held: only while the player is within 3 blocks of the map's yCenter (Y difference -3..3). Drawn radius 16 pixels around the player; per tick only one column in 16 updated (same scheme as the magic map).
- Colour of each pixel: the block at (x, yCenter, z) in the chunk. Map colour index comes from the block's material map colour; the colour byte stored is colour index times 4 plus a tint (tint 1 normal, 2 when a block above the layer was found, 0 when below), so the tint shows relief.
- Maze map: a stone block is shown as its material colour. Ore map (mapOres): a stone block at the layer is replaced by the first non-stone block found in the Y range yCenter-3 to yCenter+3 (tint 2 if above the layer, tint 0 if below). Then the ore colour table is used:
  - Colour groups (map colour index, from the code): coal ore = group o; gold ore = group i; iron ore = group h; lapis ore = group n; redstone ore (lit and unlit) = group f; diamond ore = group g; emerald ore = group i (same as gold); any other block whose name contains "Ore" = group f (same as redstone). The group letters are the map colour table's entries; port picks its own RGB per group (exact shades unverified).
  - Redstone and generic ore share one colour in the original; keep that.
- Marker: the player marker is icon index 6 when the player is out of the layer (Y difference less than -3 or more than 3). Otherwise the normal player marker.
- Item flags: `f` (use action) returns the bow-type action for the ore map and the other for maze map (unverified which enum name; port: maps are held and drawn, no right-click use). `e` returns false (no glint). Stack size: not read, unverified.
- Use: the maze map is held and updates while the player stands in the layer; the packet sends the map pixels to the client (part 3).

### Map cloning (TFMapCloningRecipe)
- Shapeless, 3x3 grid (size 9). Accepts exactly one filled map of the given map item (fullMapID) and one or more blank maps of the matching empty kind (blankMapID). Any other item in the grid cancels the match; two filled maps cancel the match.
- Output: the same filled map item and the same map id (the map data is shared), stack count = number of blank maps plus 1. If the filled map has a custom name, the name is copied.
- No output when there is no blank map. The recipe's fixed result is null (result computed per craft).
- Registration of the recipes (which item ids pair up) is in TFRecipes, not read in this slice. Magic maps and maze/ore maps each have their own recipe pair (unverified how many recipe pairs are registered).

### Oddities and bugs (part 2)
- Cloning gives a stack of count blanks + 1 that all point to the same map id. Port: keep the same map id and the stack count, but cap at the stack size (recommend cap of 64, unverified against the original stack size).
- The ore map and maze map share one map key namespace (`mazemap_`), so the ore map and maze map made with the same id would collide. Recommend separate keys (`orem_` for ore maps) in the port.
- The magic map and maze map updates only touch one column in 16 per tick, so a new map fills in 16 ticks. Keep for parity.
- The magic map's ring test uses `(xStep + zStep) & 1` checkerboard; keep.
- Unverified: exact map colour values from the map colour table (the port must use its own palette; the ore colours above are the intended hues, not the original RGB values).

## 2b. Note: part 2 colour list is the authoritative one (ore colour groups are below)

## 3. Packets, locate command, teleporter

### Packets (TFPacketHandler, channel names are the packet channel strings)
- `tfmagicmap` (server to client): a map update for the magic map. Payload: item id (short), map id (short), then the map's colour bytes (the same stream format as the vanilla map packet). On the client it is stored into the magic map data for that id (client world), which then draws it (part 2).
- `tfmazemap` (server to client): same format, for maze and ore maps.
- `TwilightForest` (server to client, sent when a client connects): 5 bytes, first byte 1 (the only message type), then the dimension id as a 4-byte integer. The client stores it as the mod's dimension id. Other first bytes are ignored.
- Map packets are sent only when the server has new map bytes: the map item returns bytes from its update (only when the map is held and updated); no timer. The packet is flagged as a high-priority packet.
- Port: one message per map update (item id, map id, pixels) and one handshake for the dimension id on login. A port can send the dimension id as a config value instead (no runtime change needed) and keep the map packets.

### Locate command (CommandTFLocate, command name `tflocate`)
- Command name: `tflocate`. It is a debug command. No permission check is in the lines read (class extends the vanilla command base; permission level unverified).
- Behaviour: takes the sender (must be a player), gets the player's position (rounded to block), asks the world's chunk provider for the creature spawn list for the monster type at that position.
- Output: printed to the server console only (not to chat). Lines: "Got chunk provider <name>", then for each entry "Finding monster <name>" for each spawn entry, or "No monsters!" when the list is empty.
- Port: a debug command is not needed for parity; recommend a chat reply of the list instead, or drop. Mark as a debug tool; do not ship as a gameplay command without a player-facing text (decision: drop it, record in the ticket).

### Teleporter (TFTeleporter): portal search and portal build
- Used when a player (entity) changes into the Twilight Forust dimension or back. Two steps.
- Step 1, find an existing portal (function "find"): searches a square of 200 blocks each side (401x401 columns) around the entity's X and Z. In each column it scans from the top of the world downward, finds each portal block, goes down to the bottom of the portal column, and keeps the portal bottom nearest to the entity (distance is squared 3D with the Y scaled). If a portal is found the entity is placed on top of the portal's bottom block at the portal centre, plus a random offset of -2..+2 on X and Z (not both 0), Y +1, and velocity is set to zero. If the portal is one or two blocks wide, the centre is shifted half a block toward the portal neighbours (portal block at -X, +X, -Z, +Z).
- Coordinate scale: X and Z are 1:1 (no scale). Y is scaled only for the distance weighting: overworld to TF uses Y times 2.0, TF to overworld uses Y times 0.5 (the portal pick favours vertical nearness that way). Unverified: whether this matches the vanilla nether ratio (the portal does not scale X/Z).
- Step 2, build a portal (function "make", only when step 1 finds nothing): search square of 16 blocks radius (33x33 columns) around the entity's X and Z. For each column, scans from Y 127 down to 0 for solid ground (solid top with air above), then tries 4 orientations (a rotation index from a random start 0..3, offset by the scale) of a 4-wide, 5-high frame: the 4x5 area above the ground must be solid at the bottom row (row -1 must be solid-top material) and solid (full blocks) above. A frame that fits is scored by squared distance to the entity (Y scaled as above) and the nearest wins. If no full frame exists, a smaller fallback search uses 2 orientations and a 4x4 pattern. If still nothing, the portal is built at the entity's own column.
- Build (makePortalAt): Y is clamped to 30..118 and then moved down by one. The 4x4 ring is laid as grass at the bottom row (Y-1 row for the 2x2 base is dirt), then a 2x2 of portal blocks at Y (the portal core), air cleared in the 4x5 area above (Y+1..Y+5, X -1..+2, Z -1..+2), and nature blocks (plants chosen at random by the teleporter's random) placed on the Y+1 ring. The entity is then moved onto the portal.
- The teleporter flags the world as changed (world.r = true) for the build.
- Port: keep 1:1 X/Z search, 200-block search for existing portals, 16-block build search, Y clamp 30..118, 2x2 core, 4x5 clear. Nature block list is in the plant set (see part 5).
- Unverified: the exact plant ids placed around the portal and whether the entity offset (random -2..2) is used on the build path (only the find path shows it in the lines read).

### Oddities and bugs (part 3)
- The locate command prints to the console and does not reach the player; port should not copy the debug output as gameplay.
- The map packet is per map item tick; with many players holding a map each sends its own packets. Recommend a limit (one packet per map per second) in the port.
- The teleporter's scale on Y is inverted in the usual sense (it multiplies Y by 2 going up); keep the same numbers so portal picks match.
- Unverified: whether packets for maps are sent to every player or only the holder.

## 3b. Tick handler for portals (see part 4 for config)

- TFTickHandler is a per-player tick, run every 20 ticks (nextTickSpacing 20). Range 32 blocks around the player (box of 32 on each axis) is searched for dropped item entities. If the player is in the overworld, or in the Twilight Forust dimension, or the config allows portals in other dimensions, the check runs.
- Admin-only mode (config key adminOnlyPortals): the check runs only for players in the server's operator list (names compared in lower case), and the search range is cut to 4 blocks.
- Trigger: a dropped item entity whose stack is the item "n" in the item table (diamond in the names table, the Twilight portal ingredient; confirm the exact item id) and which is inside a particular block material (material check of the item's box; the material is not named in this slice, unverified which).
- Each check spawns 2 "spell" particles at the item (Gaussian velocity 0.02 on each axis, y offset +0.2).
- Then the portal block class tries to build a portal at the item's block position (tryToCreatePortal, not read in this slice). On success the player gets the twilight portal achievement.
- Protected structures: nothing is stopped in this handler. Any protection for structure blocks is in the portal block's build check (not read here). Unverified.
- Port: 20-tick check, 32-block range, the spell particle, the admin-only flag, and the achievement.

## 3c. Dimension and item ids are in part 4.

## 4. Mod class, config, ids, registrations, localization

### Dimension and provider
- Mod id `TwilightForest`, version 1.15.4 (mcversion 1.4.7, Forge).
- Dimension id: config `dimension.dimensionID`, default 7. Provider id (not configurable) is -777. Backup dimension id -777 is used when the configured id is already taken (warning logged, backup id used for the session).
- On the client, the server's dimension id (from the `TwilightForest` handshake, part 3) replaces the local one for the session; the change is not saved.
- Tick handler is registered on the server side only, every 20 ticks (part 3b).
- Load order: config read in pre-init, blocks/items/creatures/recipes/tile entities in init, dimension registration in post-init, Thaumcraft integration only if Thaumcraft is loaded (optional).
- Client-only proxy `twilightforest.client.TFClientProxy`, server proxy `TFCommonProxy`.

### Config file (single file, Forge Configuration)
- Section `dimension`:
  - dimensionID = 7 (dimension id for the Twilight Forust).
- Section `general`:
  - SilentCicadas = false (mute cicadas).
  - AllowPortalsInOtherDimensions = false (portals may be made outside the overworld; "may be an exploit").
  - AdminOnlyPortals = false (portal check only for ops, range cut to 4 blocks).
  - TwilightForestSeed = "" (empty uses the world seed; otherwise overrides the seed for TF generation).
  - CreatureCompatibility = false (when true, mob ids are read from the `creature` section; otherwise fixed ids are used).
- Section `Critter`/`Portal`/... (block ids, `getBlock`), default ids 2160 to 2184:
  - Critter 2160 (firefly, key name for idBlockFirefly), Portal 2162, Log 2163, Leaves 2164, Mazestone 2165, Hedge 2166, BossSpawner 2167, FireflyJar 2168, Plant 2169, Roots 2170, Cicada 2171, UncraftingTable 2172, FireJet 2173, Nagastone 2174, Sapling 2175, MagicLog 2176, MagicLeaves 2177, Moonworm 2178, MagicLogSpecial 2179, TowerWood 2180, TowerDevice 2181, TowerAntenna 2182, TowerTranslucent 2183, Trophy 2184. (Key 2161 is not used.)
- Item ids (`getItem`), default 27701 to 27773 in this order: NagaScale 27701, PlateNaga 27702, LegsNaga 27703, ScepterTwilight 27704, ScepterLifeDrain 27705, ScepterZombie 27706, WandPacification 27707, OreMeter 27708, MagicMap 27709, MazeMap 27710, OreMap 27711, Feather 27712, MagicMapFocus 27713, MazeMapFocus 27714, (27715 unused), LiveRoot 27716, IronwoodRaw 27717, IronwoodIngot 27718, IronwoodHelm 27719, IronwoodPlate 27720, IronwoodLegs 27721, IronwoodBoots 27722, IronwoodSword 27723, IronwoodShovel 27724, IronwoodPick 27725, IronwoodAxe 27726, IronwoodHoe 27727, Torchberries 27728, SpawnEgg 27729, VenisonRaw 27730, VenisonCooked 27731, HydraChops 27732, FieryBlood 27733, HydraTrophy 27734, FieryIngot 27735, FieryHelm 27736, FieryPlate 27737, FieryLegs 27738, FieryBoots 27739, FierySword 27740, FieryPick 27741, SteeleafIngot 27742, SteeleafHelm 27743, SteeleafPlate 27744, SteeleafLegs 27745, SteeleafBoots 27746, SteeleafSword 27747, SteeleafShovel 27748, SteeleafPick 27749, SteeleafAxe 27750, SteeleafHoe 27751, MinotaurAxe 27752, MazebreakerPick 27753, TransformPowder 27754, MeefRaw 27755, MeefSteak 27756, MeefStroganoff 27757, MazeWafer 27758, EmptyMagicMap 27759, EmptyMazeMap 27760, EmptyOreMap 27761, OreMagnet 27762, CrumbleHorn 27763, PeacockFan 27764, MoonwormQueen 27765, CharmOfLife1 27766, CharmOfLife2 27767, CharmOfKeeping2 27768, CharmOfKeeping3 27769, CharmOfKeeping1 27770, TowerKey 27771, BorerEssence 27772, Carminite 27773.
- Section `creature` (only read when CreatureCompatibility is true; otherwise the same numbers are fixed in code). Keys `entity.id.<Name>`, default ids: WildBoar 177, BighornSheep 178, WildDeer 179, Redcap 180, SwarmSpider 181, Naga 182, NagaSegment 183, SkeletonDruid 184, HostileWolf 185, TwilightWraith 186, HedgeSpider 187, Hydra 189, Lich 190, Penguin 191, LichMinion 192, LoyalZombie 193, TinyBird 194, Squirrel 195, Bunny 196, Raven 197, QuestRam 198, Kobold 199, Boggard 201, MosquitoSwarm 202, DeathTome 203, Minotaur 204, Minoshroom 205, FireBeetle 206, SlimeBeetle 207, PinchBeetle 208, MazeSlime 209, RedcapSapper 210, MistWolf 211, KingSpider 212, Firefly 213, MiniGhast 214, TowerGhast 215, TowerGolem 216, TowerBoss 217, TowerTermite 218, TowerBroodling 219. (Id 188 and 200 are skipped.)
  - Bug: the three tower ids TowerTermite, TowerBroodling, TowerBoss all read the key `entity.id.TowerSnowman` (see oddities).
- Section `biome` (biome ids, default 70 to 87): Lake 70, TwilightForest 71, TwilightForestVariant 72, Highlands 73, Mushrooms 74, Swamp 75, Stream 76, Snowfield 77, Glacier 78, Clearing 79, ClearingBorder 80, LakeBorder 81, DeepMushrooms 82, MajorFeature 83, MinorFeature 84, DarkForest 85, EnchantedForest 86, FireSwamp 87.
- Vehicle/projectile entity ids (`idVehicleSpawn*`) are not read in this slice (set after line 800 or in the entity block; unverified).

### Entity registrations (tracking range, update frequency, send velocity)
- Hydra head: name `HydraHead`, fixed id 11, tracking 150, update 3, velocity off.
- Projectiles (velocity on): nature bolt `tfnaturebolt` (150, 5), lich bolt `tflichbolt` (150, 2), twilight wand bolt `tftwilightwandbolt` (150, 5), tome bolt `tftomebolt` (150, 5), hydra mortar `tfhydramortar` (150, 3), lich bomb `tflichbomb` (150, 3), moonworm shot `tfmoonwormshot` (150, 3), slime blob `tfslimeblob` (150, 3).
- Effects (velocity on): charm effect `tfcharmeffect` (80, 3), emitter spark `tfemitterspark` (80, 3).
- Creatures (`TFCreatures.registerTFCreature`, with spawn egg colours where given): Wild Boar, Bighorn Sheep, Wild Deer, Redcap, Swarm Spider, Naga, Naga Segment, Skeleton Druid, Hostile Wolf, Twilight Wraith, Hedge Spider, Hydra, Twilight Lich, Penguin, Lich Minion, Loyal Zombie, Tiny Bird, Forest Squirrel, Forest Bunny, Forest Raven, Questing Ram, Twilight Kobold, Boggard, Mosquito Swarm, Death Tome, Minotaur, Minoshroom, Fire Beetle, Slime Beetle, Pinch Beetle, Maze Slime, Redcap Sapper, Mist Wolf, King Spider, Firefly, Mini Ghast, Tower Ghast, Tower Golem, Tower Termite, Redscale Broodling, Tower Boss (42 creature names, id per config above).

### Tile entities (registered by name, no numeric ids)
- Firefly, Cicada, Naga Spawner, Lich Spawner, Hydra Spawner, Swamp Smoker, Popping Flame Jet, Lit Flame Jet, Moonworm, Tower Builder, Tower Reverter, TF Trophy.

### Thaumcraft integration (optional)
- Only when Thaumcraft is loaded. Registers aspect tags for biomes (16 biomes), items (feather, live root, ironwood ingot, torchberries, fiery blood, trophy, steeleaf, mazebreaker, scepters, charms, maps, etc.) and blocks (firefly, leaves, mazestone, hedge with meta 0 and 1, root, cicada, uncrafting table, fire jet, nagastone, magic leaves, tower blocks, trophy, plant with metas 8, 9, 13, 15, sapling, moonworm). Port: out of scope for the first version (record as a gap).

### Localization
- Three language files: en_US, ru_RU, de_DE (`lang/*.xml`). Only en_US is listed here. Names shown (English):
  - Blocks: Twilight Oak Wood, Canopy Tree Wood, Mangrove Wood, Darkwood Wood; Twilight Oak Leaves, Canopy Tree Leaves, Mangrove Leaves, Rainbow Oak Leaves; Firefly; Cicada; Twilight Forust Portal; Mazestone, Mazestone Brick, Chiseled Mazestone, Decorative Mazestone Brick, Cracked Mazestone Brick, Mossy Mazestone Brick, Mazestone Mosiac (spelling as in file), Mazestone Border, Mazestone Ceiling; Hedge, Darkwood Leaves; Naga Spawner, Lich Spawner, Hydra Spawner; Firefly Jar; Fiddlehead, Mushgloom, Torchberry Plant, Root Strands; Roots, Liveroots; Uncrafting Table; Smoking block, Fire Jet, Popping Fire Jet, Flaming Fire Jet; Nagastone Head (x4 variants), Nagastone (x12 variants); Sickly Twilight Oak Sapling, Canopy Tree Sapling, Twilight Mangrove Sapling, Darkwood Sapling, Robust Twilight Oak Sapling, Tree of Time Sapling [WIP], Tree of Transformation Sapling [WIP], Miner's Tree Sapling [WIP], Sorting Tree Sapling [WIP], Rainbow Oak Sapling; Moonworm; Timewood, Transwood, Minewood, Sortingwood; Timewood Clock [WIP], Heart of Transformation [WIP], Minewood Core [WIP], Sortingwood Engine [WIP]; Timewood Leaves, Leaves of Transformation, Miner's Leaves, Sorting Leaves; Towerwood Planks, Encased Towerwood, Cracked Towerwood, Mossy Towerwood, Infested Towerwood; Reappearing Block, Active Reappearing Block, Vanishing Block, Active Vanishing Block, Locked Vanishing Block, Unlocked Vanishing Block, Tower Builder, Active Tower Builder, Inactive Tower Builder, Anti-builder, Ghast Trap [WIP], Active Ghast Trap [WIP], Carminie Reactor [WIP], Active Carminie Reactor [WIP]; Reappearing Block, Active Reappearing Block, Built Tower Block, Active Built Tower Block, Anti-built Block; Twilight Forust Trophy.
  - Items: Naga Scale, Naga Scale Tunic, Naga Scale Leggings, Scepter of Twilight, Scepter of Life Draining, Zombie Scepter, Ore Meter [WIP], Magic Map, Maze Map, Maze/Ore Map, Raven's Feather, Magic Map Focus, Maze Map Focus, Liveroot, Raw Ironwood Materials, Ironwood Ingot, Ironwood Helm/Plate/Legs/Boots/Sword/Shovel/Pick/Axe/Hoe, Torchberries, Raw Venison, Venison Steak, Hydra Chop, Fiery Blood, Hydra Trophy, Fiery Ingot, Fiery Helm/Plate/Legs/Boots/Sword/Pick, Steeleaf, Steeleaf Helm/Plate/Legs/Boots/Sword/Shovel/Pick/Axe/Hoe, Minotaur Axe, Mazebreaker, Transformation Powder, Raw Meef, Meef Steak, Meef Stroganoff, Maze Wafer, Blank Magic Map, Blank Maze Map, Blank Maze/Ore Map, Ore Magnet, Crumble Horn, Peacock Feather Fan, Moonworm Queen, Charm of Life I and II, Charm of Keeping I, II and III, Tower Key, Borer Essence, Carminite; Spawn (egg).
  - Enchantment: Fiery Aura. Creative tab: Twilight Forust.
  - Entities: Wild Boar, Bighorn Sheep, Wild Deer, Redcap, Swarm Spider, Naga, Naga Segment, Skeleton Druid, Hostile Wolf, Twilight Wraith, Hedge Spider, Hydra, Hydra Head, Twilight Lich, Penguin, Tiny Bird, Forest Squirrel, Forest Bunny, Forest Raven, Questing Ram, Kobold (internal name Twilight Kobold), Boggard [NYI], Lich Minion, Loyal Zombie, Mosquito Swarm, Death Tome, Minotaur, Minoshroom, Fire Beetle, Slime Beetle, Pinch Beetle, Maze Slime, Redcap Sapper, Mist Wolf, King Spider [WIP], Firefly, Carminite Ghastling (Mini Ghast), Carminite Ghastguard (Tower Ghast), Carminite Golem [WIP], Towerwood Borer [WIP] (Tower Termite), Carminite Broodling (Redscale Broodling), Unnamed Tower Boss [WIP].
- Port note: the "[WIP]" names are shown in the original; port should drop [WIP] items or mark them, since they are not playable.

### Oddities and bugs (part 4)
- Three tower mob ids read the same config key (`entity.id.TowerSnowman`); fix by using one key per mob.
- Creature ids are config-driven only with CreatureCompatibility; port should use fixed ids (fewer config keys).
- Dimension id default 7 can collide with other mods; keep the backup and the warning.
- Hydra head uses fixed entity id 11, not from config.
- Thaumcraft tags are optional; first port skips them.
- The config comment text is in code; port keeps the keys and defaults, comments go in the ticket.

## 4b. Tracking numbers are in the registrations above.

## 5. Block renderers (twilightforest/client)

- RenderBlockTFPlants (plant block, render id set by the mod): no inventory model (inventory render is empty). World render: if the block's metadata is 15 nothing is drawn; otherwise the normal cross-plant model is drawn for the block. The plant block's shape is therefore a cross (two crossed quads, vanilla plant shape); no 3D box. Not a cube. Metadata 15 is an invisible state (used by the plant block for hidden plants).
- RenderBlockTFCritters (critter block): inventory empty; world render returns false, so nothing is drawn by this renderer. The critter visuals are drawn by its tile-entity renderers (TileEntityTFFireflyRenderer, Moonworm, Cicada, Trophy; not read in this slice).
- RenderBlockTFFireflyJar (firefly jar):
  - Jar body: a box from x 3/16 to 13/16 (0.1875 to 0.8125), y 0 to 7/8 (0.875), z 3/16 to 13/16. Uses the top texture (sprite index 7) on top and bottom, and the side texture (index 8) on the four sides.
  - Lid: a smaller box from x 0.25 to 0.75, y 0.75 to 1.0, z 0.25 to 0.75; all faces use the lid texture (index 9).
  - Inventory item: the same two boxes, drawn centred (translate by -0.5), with the bottom face in the top-texture index. Shows as a 3D item (shouldRender3DInInventory true).
  - Port: two boxes as above; textures: top 7, side 8, lid 9 from the jar's sheet (new art).
- RenderBlockTFMagicLeaves (magic leaves):
  - Full cube (0 to 1 on all axes). Each face takes its texture from the block's per-face texture index (faces 0 to 5: bottom, top, north, south, west, east).
  - Rotation: the low 2 bits of metadata pick a mode. Mode 0 uses fixed rotations (texture turned 0 or 90 or 180 degrees on the sides, no random). Modes 1 and 2 pick a random-looking turn per block from (x + y + z) & 3, applied to the top/bottom and sides (mode 2 swaps which axis is rotated). Mode 3 turns each face by (x + y + z) & 3.
  - Inventory: cube drawn with the block colour when the colour tint is on (colour from the block's colour per metadata); shows as a 3D item.
  - Port: cube with per-face textures; rotation: take the same four modes, use the block's position for the random turn (deterministic, no random per frame).
- RenderBlockTFNagastone (nagastone):
  - Full cube, per-face textures by facing. The metadata has a type (bits 12) and an orientation (bits 0-3). Type 0 (plain block) rotates the top and sides by 90 degrees according to the 4 orientations (a table of 4 entries, each giving two rotations). Types 4 and 8 (head types) rotate the top and sides and the side pairs by the orientation (table of 4 entries with an extra 180-degree turn on two sides). Type 12 (the carved variant) has 2 rotation entries and a 4-side variant for orientation 2.
  - Inventory: cube drawn centred, shows as a 3D item.
  - Port: cube with the same rotation tables; the head textures are part of the block contract (not read here).
- Common oddity: all cube renderers here call the normal face renderer with a per-face texture index and a rotation field. Port uses the block's face textures from the contract instead of the rotation fields.
- Unverified: exact pixel texture indices for each face (the index values come from the block's own texture calls, not read here).

## 5b. Full texture and sound list is in part 6.

## 6. Credits, licence and archive contents (assets/direwolf20/mods/TwilightForest.zip)

- mcmod.info: name "The Twilight Forust", modid TwilightForest, description "An enchanted forest dimension.", mcversion 1.4.7, version 1.15.4, author "Benimatic (Ben Mazur)", credits "By Benimatic", logo `twilightforest/twilightforest_logo.png`, url is a forum link (not copied), no dependencies.
- Licence: no LICENSE, LICENCE, README or other text file inside the archive (only mcmod.info, no .txt). Licence status: unknown, all rights unverified; treat as All-Rights-Reserved for the purpose of the clean-room rule (write behaviour from gameplay only, draw new textures).
- Archive: 557 files, 2,903,260 bytes uncompressed.
- Largest textures: hydra4.png 33,187 B, questram.png 19,546 B, items.png 15,115 B, terrain.png 37,937 B (terrain is the largest sheet), twilightforest_logo.png 15,554 B, towergolem.png 7,888 B. Sprites are mostly 0.4 to 4.6 KB. Atlas sheets: items.png, terrain.png, mapicons.png (892 B).
- Textures list (name, size in bytes): animtest 4575, bighorn 4124, bunnybrown 1118, bunnydutch 380, bunnywhite 902, cicada-model 419, fiery_1 2178, fiery_2 1054, firebeetle 2114, firefly-tiny 674, ghost-crown 162, ghost 1811, guigoblintinkering 1093, hedgespider 3369, hydra4 33187, hydramortar 899, ironwood_1 2207, ironwood_2 1000, items 15115, kingspider 1703, kobold 2296, mapicons 892, mazeslime 638, minoshroom taur 2644, minotaur 1423, mistwolf 2680, moonworm 636, mosquitoswarm 2009, nagahead 3872, nagasegment 4061, naga_scale_1 1955, naga_scale_2 913, penguin 1770, pinchbeetle 1949, questram 19546, questram_lines 4121, raven 1062, redcap 2191, redcapsapper 2109, skeletondruid 2633, slimebeetle 3305, squirrel2 1140, steeleaf_1 2318, steeleaf_2 981, swarmspider 3363, terrain 37937, tinybird blue 729, brown 919, gold 768, red 826, towerbroodling 1267, towerghast 1158, towerghast_fire 1202, towerghast_openeyes 1199, towergolem 7888, towertermite 1553, twilightforest_logo 15554, twilightlich64 4207, wildboar 2103, wilddeer 1601, wraith 1723.
- Sounds (in `sounds/`): cicada2 93,868; cicada3 101,942; hydra: death 87,241, growl1 12,711, growl2 21,336, growl3 29,844, hurt2 13,264, hurt4 12,517, hurt5 14,753, hurt6 15,198, roar3 30,269, roar4 35,712, warn1 19,710; mosquito: animals132.wav 106,442, mosquito.wav 27,716; naga: hiss0 22,674, hiss1 16,617, hiss2 13,580, hurt0 7,706, hurt1 9,270, hurt2 6,813, rattle0 18,272, rattle1 15,169; raven: caw0 3,946, caw1 3,832, squawk0 4,652, squawk1 4,365; redcap: redcap0 17,550, redcap1 17,479, redcap2 17,407, redcap3 21,339, redcap4 19,352, redcap5 19,173, die0 24,048, die1 23,472, die2 18,555, hurt0 12,916, hurt1 15,365, hurt2 13,739, hurt3 13,104; tinybird: chirp0 6,553, chirp1 6,719, chirp2 4,472, hurt0 6,750, hurt1 7,424, song0 14,374, song1 28,730; wraith: wraith0 17,927, wraith1 16,760, wraith2 20,022, wraith3 20,102.
- Not in the archive but registered in code: kobold sounds (growl, sniff, snort, hurt, die) are listed in TFSounds and the archive has no kobold folder under sounds (sounds missing from the archive: kobold, nothing else found in the listing; unverified).
- Lang files: de_DE.xml 14,171 B, en_US.xml 14,269 B, ru_RU.xml 17,813 B (in `lang/`).
- Port: take sprites and sounds only from this archive as reference; new art and sounds.

## 7. Structure usage check

- Grep over assets/decompiled/TwilightForest for StructureStrongholdStart and ComponentHillMaze: no matches. Neither class is used by any file in the decompiled TwilightForest tree. The grep covered the whole folder.
- Consequence: nothing in this mod calls them; treat them as unused code (the stronghold generator in `world/MapGenTFStronghold` is a different class; not in scope).
- Maze and Treasure chest roll counts are out of scope (belong to others).

## 8. Final notes

- Unverified items are marked in each part. Main unclear: particle base size, map colour palette, vehicle entity ids, portal frame blocks and plant ids, the item "n" for the portal (diamond per the table), the exact magic leaf face indices.
