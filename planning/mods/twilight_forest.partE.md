# Twilight Forust outline, part E (world, GenLayer chain, caves and ravines, biomes)

Source: assets/decompiled/TwilightForest (TF-prefixed classes). Clean-room behaviour notes in our own words. Vanilla base classes are obfuscated; they are named by role. Anything guessed is marked "unverified".

## 0. Constants (TFWorld, lines 3-7)

- SEALEVEL = 32, WORLDHEIGHT = 128 (usable build columns 0..127), MAXHEIGHT = 256 (declared, not used in this part).

## 1. Dimension (WorldProviderTwilightForest, 8-112)

- Save folder "DIM" + configured dimension id. Welcome "Entering the Twilight Forust", depart "Leaving the Twilight Forust", display name "Twilight Forust".
- Fixed sky colour (0.168, 0.180, 0.387) from the client sky hook; star brightness always 1.0; celestial angle hook returns no sky arrays.
- Fog/light tint hook: base colour (0.753, 1.0, 0.847) scaled by a curve clamped to 0..1 (R and G by b*0.94+0.06, B by b*0.91+0.09). The curve input is a fixed angle term, so the tint is constant.
- Per-world sky-light factor 0.225 (constant for every time).
- isDaytime() is false. The day/night clock is not used for spawning here.
- Horizon height 32.0.
- The height hook returns 33 (meaning unverified; probably a height limit or a void line).
- The sky-less hook returns true (sky-less flag; unverified which vanilla check). The sky-light hook returns false (sky-has-light check; unverified).
- No custom respawn code in this file (unverified elsewhere).
- Chunk provider: ChunkProviderTwilightForest(world, seed, mapFeatures). Biome source: TFWorldChunkManager(world).
- getBiomeGenForCoords falls back to Twilight Forust when the base lookup returns null.
- Seed: if the configured seed text is non-empty, its hash code is the world seed; otherwise the normal seed.

## 2. Biome registry (TFBiomeBase, 15-133)

Biome ids come from config (TwilightForestMod.id*). On class init, checkForBiomeConflicts logs a warning if any id is already used by a non-TF biome. Names and map colours (decimal in source, hex computed here):

| field | shown name | map colour |
|---|---|---|
| tfLake | Twilight Lake | 0x0000FF |
| twilightForest | Twilight Forust | 0x005500 |
| twilightForest2 | Dense Twilight Forust | 0x005522 |
| highlands | Highlands | 0x556644 |
| mushrooms | Mushrooms | 0x446622 |
| swamp | Twilight Swamp | 0x334422 |
| stream | Twilight Stream | 0x3253B7 |
| snow | Snowy Forest | 0xCCFFFF |
| glacier | Glacier | 0x7777BB |
| clearing | Twilight Clearing | 0x349B34 |
| clearingBorder | Clearing Border | 0x006600 (layer marker) |
| lakeBorder | Lake Border | 0x006633 (layer marker) |
| deepMushrooms | Lots of Mushrooms | 0x663322 |
| majorFeature | Major Feature | 0xFF0000 (layer marker, not a real biome) |
| minorFeature | Minor Feature | 0xAA0000 (layer marker, not a real biome) |
| darkForest | Dark Forest | 0x003311 |
| enchantedForest | Enchanted Forest | 0x115566 |
| fireSwamp | Fire Swamp | 0x42231A |

Field meanings in the base class (by use): base terrain height, height variation, temperature, rainfall, water colour override, top block, filler block, decorator, monster list, creature list, water-creature list, ambient list, numeric biome id. The two colour hooks (which one is grass and which is foliage: unverified). the default value hook returns 0.12 (meaning unverified).

Base spawn lists (creature list K): Bighorn weight 12 group 4-4; Boar 10 (4-4); a passive base animal 10 (4-4); Deer 15 (4-5); a passive pack animal 5 (4-4); Tiny Bird 15 (4-8); Squirrel 10 (2-4); Bunny 10 (4-5); Raven 10 (1-2). Ambient list M: Mobile Firefly 10 (8-8).
Base decorator defaults: 10 trees and 2 grass per chunk.
Base tree-type chooser (a(Random)): 1 in 5 gives a top-type generator; else 1 in 10 gives a tree-style generator; else the biome default. Drop chooser (b): 1 in 4 gives two of the base drop, else one. (Exact generator classes: unverified.)

Per-biome settings (only non-default values listed; D, E, F, G as above):

- Twilight Forust (twilightForest): plain subclass, no overrides.
- Dense Twilight Forust (twilightForest2): temperature 0.7, rainfall 0.8, base height 0.15, variation 0.4. Trees 25, grass 15, flowers 8 per chunk. Tree-type chooser: 1 in 5 gives a log-column (block class params 3,0), 1 in 10 gives an air-or-stub, else default. Drop: 3 in 4 two of base, else one.
- Highlands: base height 2.5, variation 0.4, temperature 0.5, rainfall 0.3. Canopy count -999 (none). Chooser: 1 in 4 a stone-style column, 1 in 10 an overgrown patch, else default.
- Mushrooms: rainfall 0.8. Trees 8, mushrooms 8, big mushrooms 2 per chunk. Canopy-is-mushroom chance 0.2.
- Lots of Mushrooms (deepMushrooms): temperature 0.8, rainfall 1.0, base height 0.15, variation 0.4. Trees 1, mushrooms 12, big mushrooms 8, mycelium blobs 3 per chunk. Canopy-is-mushroom chance 0.9.
- Twilight Swamp (swamp): base height -0.25, variation 0.0, temperature 0.8, rainfall 0.9. Dead bush 1, mushrooms 8, reeds 10, clay 1, trees 2, waterlilies 6, canopy -999, lakes 2, mangroves 3 per chunk. Water colour 0xE0FFAE. Water-tint colour pair: noise mask 0xFEFEFE plus 0x4E0E4E, halved (first colour hook), and the same with the other sampler (second colour hook). Tree-type chooser: 1 in 3 a root-style column, else default. Vine pass: 50 attempts per chunk at sea level. Monsters: monster list gated by 1 in 20 (per call, a per-biome Random with fixed seed 53439). Creatures: mosquito swarm (weight 10, group 1-1, from the monster-type list), another monster-type entry (10, 4-4), another (10, 4-4). Mosquito swarm is a monster-type entry; the other two are unverified classes.
- Twilight Stream (stream): base height -0.75, variation -0.1, temperature 0.5, rainfall 1.0. Waterlilies 2 per chunk; creature list cleared.
- Snowy Forest (snow): temperature 0.125, rainfall 0.9. Trees 7, grass 1 per chunk; canopy -999. Creatures: Penguin? no (only glacier adds penguins). Snow and ice on top (see glacier). Snow falls on, rain is off (hook c true, hook d false).
- Glacier (glacier): temperature 0.0, rainfall 0.1. Trees 1, grass 0, canopy -999. Creature list adds Penguin weight 10 group 4-4. Tree-type chooser: 1 in 3 an ice-style block, else a snow-style column. Snow on, rain off. Post-decorate: 1 in 4 a penguin group at sea level.
- Twilight Clearing (clearing): base height 0.01, variation 0.0, temperature 0.8, rainfall 0.4. Trees none (-999), canopy none, flowers 4, grass 10 per chunk. Drop: one of the base drop (2 at 1 in 4 is in base, but clearing forces 1 by its own drop chooser).
- Clearing Border, Lake Border: plain TFBiomeTwilightForest class; used only as layer markers.
- Twilight Lake (tfLake): base height -1.9, variation 0.5, temperature 0.66, rainfall 1.0. Water-creature list gets an entry (weight 10, group 4-4, class unverified).
- Dark Forest (darkForest): temperature 0.7, rainfall 0.8, base height 0.05, variation 0.05. Decorator is TFDarkForestBiomeDecorator (section 5). Canopy 5, trees 10, grass none (-99), flowers none, mushrooms 1, dead bush 10. Monster list gated by 1 in 20 per call (per-biome Random, not world-seeded). Monster list: weight 1 (1-4) (class unverified), 5 (1-4) (unverified), 5 (1-4) (unverified), Mist Wolf 10 (1-4), Skeleton Druid 10 (1-4), King Spider 10 (1-4), Kobold 10 (4-8). Tree-type chooser: 1 in 5 a log-column (params 3,0), 1 in 8 the top block, else default. Colour hooks: first colour hook = ((grass noise & 0xFEFEFE) + 0x1E0E4E) / 2 and the second hook the same with the other sampler.
- Enchanted Forest (enchantedForest): decorator grass 15, flowers 8 per chunk. Colour hooks: random masked to 0xFFFF00 plus random 0..255. Tree-type chooser: 1 in 15 small rainbow tree, 1 in 50 large rainbow tree, 1 in 5 top block, 1 in 10 a stub, else default. Drop: 2 in 3 two of base; else 1 in 3 a plant item (meta 8), else one. Post-decorate: 20 vine attempts at sea level.
- Fire Swamp (fireSwamp, protected constructor): base height -0.25, variation 0.0, temperature 1.0, rainfall 0.4. Dead bush 2, mushrooms 8, reeds 4, clay 1, trees 3, waterlilies 6 per chunk; canopy -999; lava pool chance 0.125; mangroves 3. Water colour 0x6C2C2C. Fog colour 0x572E23 and sky-tint 0x64260F (the two colour hooks; which is which unverified). Tree-type chooser: 1 in 3 a root-style column, else default. Post-decorate: 50 vine attempts at sea level; then if the nearest TF feature allows decorations: 1 in 4 a smoker jet (meta 0) at sea level; one fire jet (meta 8) per chunk at sea level.

Biome-level terrain function (chunk provider, section 6) reads D, E and F.

## 3. Biome decorator (TFBiomeDecorator, 22-225)

Defaults: canopyPerChunk 1, chanceCanopyIsMushroom 0.0, myceliumPerChunk 0, lakesPerChunk 0, lavaPoolChance 0.0, mangrovesPerChunk 0. Setters (exact names): setTreesPerChunk, setBigMushroomsPerChunk, setClayPerChunk, setDeadBushPerChunk, setMushroomsPerChunk, setFlowersPerChunk, setReedsPerChunk, setWaterlilyPerChunk, setGrassPerChunk. Setter field names are unverified.

Decorate (decorate(world, rand, mapX, mapZ)); nearest feature decides whether chunk decorations run:
- If nearest feature does NOT allow decorations: underground pass, then ore pass only.
- Otherwise, in order:
  1. Underground pass (always).
  2. 1 in 24: hollow tree at a random column.
  3. 1 in 6: one random feature from the table below (result ignored).
  4. Canopy: count = canopyPerChunk + random 0..1. Each: if canopy-mushroom roll passes (chanceCanopyIsMushroom), a canopy mushroom; else 1 in 24 a huge canopy tree; else a canopy tree.
  5. lakesPerChunk lake attempts at surface.
  6. One lava pool attempt if random <= lavaPoolChance.
  7. myceliumPerChunk mycelium blobs (blob size 5).
  8. mangrovesPerChunk mangrove trees.
  9. Base decorator pass (ores etc.).
- Ore pass (decorateOnlyOres) calls the base ore pass with the chunk origin (base content unverified).

Underground pass (decorateUnderground): 12 plant-root attempts at height 64; 20 wood-root attempts at random height 0..63; 50 cave-water attempts at random height 4..27; 3 hanging-berry attempts at height 64.

Random feature table (uniform 0..5): stone circle, well, witch hut, outside stalagmite, foundation, monolith. (Structures belong to other workers.)

## 4. Dark forest decorator (TFDarkForestBiomeDecorator, 9-104)

- Chunk decorations only when the nearest feature allows them: canopy trees (count canopyPerChunk + random 0..1) use the dark canopy generator at surface.
- Tree pass: trees count (setTreesPerChunk) each at getGroundLevel, using the biome tree chooser.
- Dead bush pass: count C, random height 0..127, bush generator of dead-bush type.
- Mushroom pass: count D; each iteration: 1 in 8 a small mushroom at ground; 1 in 16 a big mushroom at ground; 1 in 24 a plant (meta 9) at ground.
- 1 in 4: a mushroom at random height 0..127. 1 in 8: a big mushroom at random height 0..127.
- Underground and ore passes always run afterwards.
- getGroundLevel(x,z): scan from sea level up to 126; the first grass-type block gives its height +1; if none, the last dirt-type height +1; else sea level. Three different ids are compared in the source; the second and third are the same test (see oddities).

## 5. World generation chain (GenLayerTF.makeTheWorld, 3-34)

Returned array: [layer0, layer1, layer2] = [merged biome map (used for terrain cells and feature-chunk checks), final biome map (used for block-level biome lookup), feature map (role unverified)].

Layer by layer, starting from the root:
1. Biome layer (GenLayerTFBiomes, seed 1). Each cell: 1 in 15 a rare biome (Twilight Lake, Glacier, Lots of Mushrooms, Enchanted Forest, Fire Swamp, equal chance); else one of 7 common biomes equally (Twilight Forust, Dense Twilight Forust, Highlands, Mushrooms, Twilight Swamp, Twilight Clearing, Dark Forest).
2. Major feature layer (GenLayerTFMajorFeatures, seed 1). Every cell = Major Feature marker. (Feature map source.)
3. Vanilla fuzzy zoom (seed 1000) on biomes, then vanilla zoom (seed 1001).
4. Biome borders (GenLayerTFBiomeBorders, seed 500). Ring of 4 neighbours (one step): a lake cell touching a non-lake (non-feature) becomes Lake Border; a clearing cell touching a non-clearing becomes Clearing Border; a Lots-of-Mushrooms cell touching a non-it becomes Mushrooms; a Glacier cell touching a non-glacier becomes Snowy Forest. Feature cells are never counted as a neighbour.
5. Vanilla zoom (seed 1002) then zoom (seed 1003) on the border map.
6. Feature zoom x4 (seed 1000 + loop index) on the major-feature map: each step doubles the grid; new cells are 0 except copies from source at even positions (sparse features).
7. Minor features (GenLayerTFMinorFeatures, seed 700): a cell with a feature keeps it. Otherwise 1 in 2: if all 8 neighbours equal this cell's biome, output a value (see oddity); else 0.
8. Clear major (GenLayerTFClearMajorFeatures, seed 700): a normal biome cell becomes 0 if any major feature lies within 4 cells (9x9 window). This is a no-biome buffer around majors.
9. Clear minor (GenLayerTFClearMinorFeatures, seed 701): a normal biome cell survives only if it is strictly greater (by id) than every other cell in the 7x7 window (centre excluded). Otherwise 0. Applies only to non-feature positive ids below the major marker.
10. Vanilla zoom (seed 1004) on the border map, then vanilla fuzzy/zoom (seed 1005) (layer used for the merge step below).
11. Stream layer (GenLayerTFStream, seed 1). For each cell compare with 4 neighbours (left, right, up, down). A stream id is written where the biome differs and the pair is NOT in the exempt list. Exempt pairs: glacier/snowy forest (both orders), lots-of-mushrooms/mushrooms (both orders), swamp/fire swamp (both orders), any Twilight Lake, any Clearing, any feature marker. Otherwise the cell is -1 (no stream).
12. Vanilla island (seed 7000) on the stream layer, then vanilla add-layer (seed 100) with the biome map: a stream id overwrites the biome where present. Output is layer0 (the 1/4-scale merged map used for terrain cells, see section 6).
13. Vanilla voronoi-zoom (seed 10) on layer0 gives layer1 candidate.
14. Feature zoom x4 (seed 1004) on the minor/major result of step 9, then GenLayerTFReinsertFeatures (seed 100): where the feature map value is >0, a major feature stays Major, else Minor Feature; where there is no feature and the biome is -1 (stream-less), the cell becomes Twilight Forust.
15. Final seed set: all three layers get the world seed.

Notes:
- GenLayerTFCheckBad (debug printer for ids outside 0..fireSwamp) and GenLayerTFRemoveFeatures are defined but not in the chain. Port: not needed.
- Vanilla layer classes (unnamed here) are obfuscated; roles above are by behaviour. Exact vanilla mapping: unverified.

## 6. Terrain (ChunkProviderTwilightForest, 9-200)

Noise setup (constructor, one Random seeded from the world seed): 7 octave-noise generators with octave counts 16, 16, 8, 4, 10, 16, 8 (the last is the mob spawner noise, not terrain). Land map: noise3 and the two big noises (noise1, noise2) at scale 684.412 horizontally and 684.412/80 or /160 vertically; noise5 scale 1.121 and noise6 scale 200 (noise6 is the height-offset term divided by 8000).

Per chunk: RNG reseeded from chunk x,z times 341873128712 and 132897987541 (Long math). The terrain grid is 4 horizontal cells of 4 blocks, 8 vertical cells of 16 blocks (9 samples, 5x5 grid of land samples). Each land sample blends the 5x5 neighbour biomes with weight 10/sqrt(d^2+0.2), halved when a neighbour is higher than the centre biome; base height D gives f2 = (weighted D*4 - 1)/8, variation E gives f1 = weighted E * 0.9 + 0.1. Offset d2 = noise6/8000, made negative-scaled when below zero, then d2*3-2; below zero: d2 halved, clamped to -1, /1.4, /2; above zero: clamp to 1, /8. Density per vertical sample k3 is then: d3 = f2 + d2*0.2, scaled by 9/16; a surface height term d5 = 9/2 + d3*4; slope d7 = (k3-d5)*12*128/128/f1; downward slope x4; density = mix of noise1 and noise2 (choosing by noise3) minus d7; the top 4 samples are pulled toward -10 by a linear factor.

Block fill: density > 0 gives stone; else if below sea level (32) gives water; else air.
Bedrock: the bottom layer is bedrock at y <= random(0..4).
Glacier columns (addGlaciers): the top stone becomes unverified (the name table gives gravel, which does not fit a glacier top), then up to 33 blocks above it become ice.
Dark forest canopy (addDarkForestCanopy): for dark forest columns (and feature cells next to dark forest), find the top stone below air or water; then fill hedge blocks (TFBlocks.hedge, meta 1) from topLevel+7-noise to topLevel+13+noise, where noise = stoneNoise/2 (noise from noiseGen4 at scale 1/32).

Surface replacement (replaceBlocksForBiome): depth k = int(stoneNoise/3 + 3 + random*0.25) at scale 1/32. Walk each column from top to bottom with a counter l:
- Top stone with l == -1 (first stone): if k <= 0 the column is top-less and filler becomes stone; if y in [sea-4, sea+1] use the biome top/filler; if below sea and top is empty then temperature f < 0.15 gives ice, else water. Place top if y >= sea-1, else filler. Set l = k.
- Else while l > 0: l -= 1, place filler; when it hits 0 and the filler is sand, l = random(0..3) and the filler becomes sandstone.

Feature marker (addFeatureMarker): if the column's feature is not "nothing", blocks 0, 1, 2 in the chunk get bedrock with metadata: low nibble of feature id, high nibble, then 1. This stores the feature id in the bottom layer of the chunk.

Hill raising (raiseHills): nearest feature (not "nothing") with centre and size. Diameter hdiam = (size*2+1)*16.
- Hills (hill1, hill2, hill3, Hydra lair): raise terrain to a cosine dome: hheight = cos(dist/hdiam*pi) * hdiam/3. Fill stone from the old ground up to old+hheight where the column has air or the mound-block. Hollow interior: hollow = hheight - 4 - size (Hydra lair uses max with a second dome at 1.5 x diameter). Below sea level inside the hill, carve air from floor SEALEVEL-3-hollow/8 up to hollow; Hydra lair floor is sea level. Lower region below sea filled with stone where missing.
- Maze and grove features (hedge maze, naga lair, quest grove): outside the boundary (size*2+1)*8-8 the ground is squished toward sea level+1 by a factor of distance/8 (clamped 0..1). Blocks above the target height become air, and blocks below become stone (fluid-type is kept).

Caves (TFGenCaves, 5-237; base class MapGenBase4096): see section 7.
Ravines (TFGenRavine, 6-172): see section 7.
Major features: MapGenTFMajorFeature runs during generation (structures; owned by other workers).

Population (populate(chunkProvider, chunkX, chunkZ), 551-613): 
- Biome at the chunk corner (+16,+16); if it is a feature marker use (+17,+17) instead.
- Reseed RNG from the world seed, derive two odd multipliers, reseed with chunk and world seed.
- If features are enabled, the major-feature generator runs; its return value disables ordinary decoration.
- Unless disabled: 1 in 4 a water pool (water) at random height 0..127; 1 in 32 a lava pool at random height up to 119 (only below sea level or 1 in 10 above).
- 8 attempts of a vanilla-style pass (vanilla class, unverified); result ignored.
- Biome populate (section 3 decorator), then a vanilla ice/snow pass (the vanilla snow and ice populate call, unverified).
- Final pass per column from the height map: 1 in ... column tops: if the block below can hold snow, place snow layer on the top; if it can freeze, place ice.

Mob spawns (getPossibleCreatures, 631-646):
- Nearest feature including more features: if it has a spawn index at this point, use the feature's list for that index.
- Underground (below sea level) monsters use the TFFeature underground list.
- Otherwise the biome's list for that creature type.

Chunk-provider flags: canSave true; saveExtra false; isChunkLoadable true; generator name "TwilightLevelSource"; loading the chunk saves nothing extra; tick returns 0 (fixed).

## 7. Caves and ravines

Caves (TFGenCaves, 5-237; MapGenBase4096):
- Per chunk: count = nextInt(nextInt(nextInt(40)+1)+1), but only with 1 in 15 chance; else 0.
- Each cave: origin (chunk x+rand16, y = nextInt(nextInt(120)+8), chunk z+rand16). 1 in 4 starts with a large node (radius 1 + rand*6, no direction), then 0..3 extra nodes.
- Node: walk with radius from (1.5 + sin(step/length*pi) * radius); a heading and pitch that turn each step (pitch damped 0.92 or 0.7 per step); length = (range-16) - nextInt(range/4) when unset, where range = world radius in chunks times 16.
- Branching: at a random step (1/4 chance skip per step), two child nodes spawn at +90 and -90 deg with radius scaled 0.5..1, and the parent stops.
- Carving: a sphere per step cuts stone, dirt and grass. Inside a 3D ball of radius, blocks below y 10 become flowing water (unverified as the lava fill; the name table gives flowing water) instead of air. Grass hit directly above a cut is replaced by the biome top block. Cutting is skipped in a step that would touch an existing fluid (flowing water or water) in the bounding area; the check breaks the carve.
Difference from vanilla (as read): the 1-in-15 gate and the large-node branch with 1 in 4, the lava fill below y 10, the grass-to-biome-top replacement, and the fluid-stop check. Vanilla values for radius and count are unverified in this pass.

Ravines (TFGenRavine, 6-172):
- Per chunk: 1 in 127 chance, and only when the nearest feature allows decorations.
- One ravine: origin (chunk x+rand16, y = nextInt(nextInt(40)+8)+20, chunk z+rand16); radius = (rand*2+rand)*2; heading and pitch as for caves; length same formula as caves; step radius 1.5 + sin(step/length*pi)*radius, times random 0.75..1.0 for both horizontal and vertical.
- Width table: per height 0..127, a multiplier 1 + random product, refreshed at height 0 and 1 in 3 steps; squared and stored. Carve only where horizontal distance^2 * width + (vertical/d7)^2/6 < 1.
- Vertical range carved: from y floor (min 1) to height 120 (WORLDHEIGHT-8).
- Stops if the footprint hits a fluid (flowing water or water) — the whole ravine aborts.
- Grass-type cells cut are replaced by the biome top block if the cell below is dirt-type.
Difference from vanilla (as read): the 1-in-127 gate, the chunk-decoration gate, the per-height width table, and the fluid-abort rule. The vanilla width and length formulas are unverified here.

TFGenCaveStalactite (5-141) is a separate generator for cave stalactites; not read in this part (other worker).

## 8. Oddities and bugs

- Dark forest decorator getGroundLevel compares the same-looking id three times in its second condition; port with one grass test and one dirt test. Original effect unverified.
- GenLayerTFMinorFeatures returns the random layer value a(major id) instead of the major marker when all 8 neighbours match. Likely a bug; port: output the major feature marker (or the minor marker) as the design intends. Behaviour change flagged.
- GenLayerTFClearMinorFeatures: the centre-exclusion test uses sz != 3 || sx != 3 while the scan runs 0..6, correct for a 7x7 window; no bug found.
- Monster gates in swamp and dark forest use a per-biome Random (swamp fixed seed 53439, dark forest unseeded), not the world seed. Port: use a world-seeded RNG (behaviour change flagged).
- Monster list gates at 1 in 20 per call mean most calls return an empty list; intended? unverified.
- Biome hex values computed by hand from decimal source; the decimal source is exact.
- The layer chain's vanilla base classes are obfuscated; exact mapping unverified.
- Chunk provider's populate runs 8 extra "abx" attempts with the result ignored; unverified meaning.

## 9. Named only (owned by other workers)

TFGenCanopyTree, TFGenCanopyMushroom, TFGenDarkCanopyTree, TFGenHugeCanopyTree, TFGenHollowTree, TFGenMyceliumBlob, TFGenMangroveTree, TFGenPlantRoots, TFGenWoodRoots, TFGenHangBerries, TFGenSmallRainboak, TFGenLargeRainboak, TFGenPenguins, TFGenFireJet, TFGenStoneCircle, TFGenWell, TFGenWitchHut, TFGenOutsideStalagmite, TFGenFoundation, TFGenMonolith, TFGenCaveStalactite, MapGenTFMajorFeature, TFFeature (nearest/directly-at lookups, feature sizes and ids), TFFeatureCache, TFFeatureCacheData, and the structure components under twilightforest/structures.

## 10. Unverified list

- Vanilla base-class mapping for the biome base class, five other obfuscated classes (names not in the table) and the layer classes.
- Which block the ids flowing water, gravel (unverified), ice, snow layer, sand and sandstone stand for (roles inferred from use).
- Exact noise octaves and the vertical density formula beyond the outline above.
- Field names of the base decorator (per-chunk counts).
- Biome tree-type and drop chooser classes (named only).
- Meaning of WorldProvider hooks i(), e(), g() and f().
