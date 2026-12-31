# RustyBiomes XL (Minecraft 1.4.7, version 3.11.0): behaviour spec

Working id `rustybiomes_xl`. Final name `rustybiomes_xl` (from the outline; confirm in planning/mod-names.json before the mod is claimed).

## 1. Overview and version target

- Original: RustyBiomes XL 3.11.0 for Minecraft 1.4.7 (Forge). Authors listed: ScottKillen, MisterFiber, TDWP_FTP (the text file spells it TDWP_FTW).
- Credits: concept and original mod by MisterFiber; artwork by bonemouse and Delocuro; code contributors Eloraam, mistaqur, SirSengir, bolte-17, allaryin.
- Licence: no LICENSE file and no licence field in gameplay. The only licence text is the MMPL notice for BuildCraft-derived oil code. Treated as **all rights reserved**: behaviour only, the oil generator written from its behaviour, the Forestry API not copied.

## 2. Systems

- **Modules.** The original has four switches: summa (worldgen, trees, biomes, plants), cautia (quicksand and its entries), fabrica (planks, slabs, stairs, walls, scarecrow, paste), amica (BuildCraft, Forestry, IC2, Thermal Expansion glue). Port: the mod is one mod; each feature group keeps its own switch in the config.
- **Biomes.** 28 custom biomes with fixed ids 32 to 59 (section 6).
- **Trees.** Eight tree shapes (section 5).
- **Generators.** Flowers and roots, tiny cactus, cat tails, leaf piles, legend oak, marsh, mountain desert well, mountain ridge (oasis, emerald, silverfish vein), vanilla-style flora (vines, melon), quicksand, wasteland grass (section 5).
- **Optional soft integrations.** BuildCraft (facades, oil deposits), Forestry (saplings, flowers, leaves, backpacks, fermenter and carpenter recipes), IC2 (humidity and nutrient bonuses per biome), Thermal Expansion (sawmill recipes). Each only when its mod is loaded. Forestry disables itself and logs once on a failed lookup.
- **Element table.** The original stores named stacks at runtime. Port: one named stack table in the mod's registry; a missing entry disables only the recipe that needs it, never crashes.

## 3. Complete registry

Block ids are `rustybiomes_xl:<name>`. Config id column is the original default, kept as the default in the port's config. A block whose id is 0 in config is not created (except the terrain ones, see Decisions).

### 3.1 Blocks (26 registry entries)

| id | name | original id | variants (metadata order) | notes |
|---|---|---|---|---|
| `autumn_leaves` | Autumn Leaves | 2200 | brown, orange, purple, yellow | leaves, decays, user-placed bit |
| `green_leaves` | Green Leaves | 2204 | fir, redwood, acacia | leaves, decays, biome tint on redwood |
| `cat_tail` | Cattail | 2201 | 1 | reed on grass or dirt beside water |
| `cracked_sand` | Cracked Sand | 255 (terrain) | 1 | sand material |
| `flower` | Flower | 2202 | autumn shrub, hydrangea, buttercups, purple flower, tiny cactus, root, toad stool, cala lilies | 8 variants |
| `tall_grass` | Tall Grass | 2203 | brown, short brown, dead, tall dead, dead yellow | 5 variants |
| `leaf_pile` | Leaf Pile | 2205 | 1 | 1/64 block high |
| `red_rock` | Red Rock | 254 (terrain) | red rock, red cobblestone, red rock brick | 3 variants |
| `sapling` | Sapling | 2207 | brown, orange, purple, yellow, fir, redwood, acacia | 7 variants |
| `custom_log` | Log | 2208 | fir, acacia | axis log, rings on ends |
| `quarter_log_nw` | Quarter Log NW | 2209 | redwood, fir, oak | one quarter of a 2x2 trunk |
| `quarter_log_ne` | Quarter Log NE | 2211 | redwood, fir, oak | |
| `quarter_log_sw` | Quarter Log SW | 2212 | redwood, fir, oak | |
| `quarter_log_se` | Quarter Log SE | 2213 | redwood, fir, oak | |
| `quicksand` | Quicksand | 2214 | 1 | cautia module |
| `planks` | Planks | 2215 | redwood, fir, acacia | fabrica |
| `wood_slab` | Wood Slab | 2216 | redwood, fir, acacia | half block |
| `wood_slab_double` | Double Wood Slab | 2217 | redwood, fir, acacia | full block, drops two slabs |
| `redwood_stairs` | Redwood Stairs | 2218 | 1 | copies redwood planks |
| `fir_stairs` | Fir Stairs | 2219 | 1 | copies fir planks |
| `acacia_stairs` | Acacia Stairs | 2220 | 1 | copies acacia planks |
| `red_rock_slab` | Red Rock Slab | 2206 | red cobblestone, red rock, red rock brick | half block |
| `red_rock_slab_double` | Double Red Rock Slab | 2222 | red cobblestone, red rock, red rock brick | full block, drops two slabs |
| `red_cobblestone_stairs` | Red Cobblestone Stairs | 2223 | 1 | copies red cobblestone |
| `red_rock_brick_stairs` | Red Rock Brick Stairs | 2221 | 1 | copies red rock brick |
| `red_cobblestone_wall` | Red Cobblestone Wall | 2210 | 1 | |

Total: 69 variant states across the 26 entries. Metadata numbering is kept from the original (section 4.1).

Names: each variant has its own shown name (section 4.2). Planks, slabs and the wall use one item per metadata so every type shows its name.

### 3.2 Items (4)

| id | name | original id | stack | durability | use |
|---|---|---|---|---|---|
| `log_turner` | Log Turner | 12870 | 1 | none | right-click an own log (custom or quarter) to turn its axis |
| `scarecrow` | Scarecrow | 12871 | 1 | none | places a scarecrow entity |
| `paste` | Cactus Paste | 12872 | 64 | none | smelts to green dye |
| `cat_tail` | Cattail (item) | block item | 64 | none | the cattail block as an item |

Decision: cat tail stack size 64 (instruction), not the 95 the constructor passes.

### 3.3 Entities (1)

- `scarecrow` (living, see section 7).

## 4. Block details

### 4.1 Metadata (kept from the original)

- Leaves: bits 0-1 type; bit 4 = user-placed (never decays); bit 8 = decaying (set by the decay pass).
- Autumn leaves type: brown 0, orange 1, purple 2, yellow 3 (values above 3 read as 3).
- Green leaves type: fir 0, redwood 1, acacia 2 (above 2 read as 0).
- Sapling: bits 0-2 type (brown 0, orange 1, purple 2, yellow 3, fir 4, redwood 5, acacia 6; above 6 read as 0); bit 8 = first growth step done.
- Flower type 0..7 as in section 3.1 (above 7 read as 7). Tall grass 0..4 (above 4 read as 4). Red rock 0..2 (above 2 read as 2). Custom log: bits 0-1 type (fir 0, acacia 1; above 1 read as 0), bits 2-3 axis (up/down 0, east-west 4, north-south 8). Quarter log: bits 0-1 type (redwood 0, fir 1, oak 2; above 2 read as 0), bits 2-3 axis, same values.
- Planks, wood slab, red rock slab: metadata 0..2 as listed in 3.1; the wall has 1 type.

### 4.2 Shown names (en_US)

- Leaves: "Brown Autumn Leaves", "Orange Autumn Leaves", "Purple Autumn Leaves", "Yellow Autumn Leaves"; "Fir Leaves", "Redwood Leaves", "Acacia Leaves".
- Saplings: "Brown Autumn Sapling", "Orange Autumn Sapling", "Purple Autumn Sapling", "Yellow Autumn Sapling", "Fir Sapling", "Redwood Sapling", "Acacia Sapling".
- Flowers: "Autumn Shrub", "Hydrangea", "Buttercups", "Purple Flower", "Tiny Cactus", "Root", "Toad Stool", "Cala Lilies".
- Tall grass: "Brown Grass", "Short Brown Grass", "Dead Grass", "Tall Dead Grass", "Dead Yellow Grass".
- Red rock: "Red Rock", "Red Cobblestone", "Red Rock Brick"; slabs "Red Rock Slab", "Red Cobblestone Slab", "Red Rock Brick Slab"; "Red Cobblestone Stairs", "Red Rock Brick Stairs", "Red Cobblestone Wall".
- Logs: "Fir Log", "Acacia Log"; quarter logs "Redwood Log", "Fir Log", "Oak Log" (the corner is not in the name).
- Planks "Redwood Planks", "Fir Wood Planks", "Acacia Wood Planks"; wood slab "Redwood Slab", "Fir Wood Slab", "Acacia Wood Slab"; stairs "Redwood Stairs", "Fir Wood Stairs", "Acacia Wood Stairs".
- Others: "Cracked Sand", "Cattail", "Leaf Pile", "Quicksand", "Log Turner", "Cactus Paste", "Scarecrow".

### 4.3 Per block

- **Autumn leaves.** Hardness 0.2, light opacity 1, grass sound, see-through, flammable 30 / fire spread 60. Colour: base leaf default (no per-type colour). Drops on harvest, shears or decay removal: sapling of its variant 1 in 20 (its sapling damage = variant), apple 1 in 200. Shears return the leaf block with type bits only. Decay: a block break marks the 3x3x3 neighbours; the decay pass checks a cube of radius 4 for wood (wood-distance up to 4 leaf steps), within a chunk-loaded radius of 5; 4 rounds; a leaf with no wood in reach is removed (drops run once).
- **Green leaves.** Same leaf rules, hardness 0.2, flammable 30 / 60. Colour: fir = default fixed foliage colour; acacia = fixed arid ramp at temperature 0.9 and humidity 0.1; redwood = foliage colour averaged over the 3x3 block column (biome-tinted). Drops: sapling 1 in 20 (fir sapling, redwood sapling, acacia sapling). Decay: wood-test cube radius 6, loaded radius 7, 4 rounds.
- **Cattail.** Hardness 0, grass sound, not opaque, box x and z 2..14 px, full height. Placed on grass or dirt with water on a horizontal neighbour; breaks when the ground or water rule fails. Drops the cattail item. Ore tag: reed type.
- **Cracked sand.** Sand material, hardness 1.2, sand sound, pickaxe (wood tier). Generated as surface and filler of the wasteland biome.
- **Flower.** Hardness 0, grass sound, box 0.3..0.7 wide, 0.6 tall. Tiny cactus has a full-block selection box and desert plant type; others plains. Grows on grass, dirt, or the mountain-ridge top block; light 8 or higher or sky-exposed. Breaks when the ground fails. Ore/forestry: hydrangea, buttercups, purple, cala lilies are basic flowers for Forestry.
- **Tall grass.** Hardness 0, grass sound, box 0.1..0.9 wide, 0.8 tall, replaceable. Ground: grass, dirt, mountain-ridge top, wasteland top. Flammable 60 / 100. Shears drop grass of the same type. Break drop: seed item, 1 in 8 for brown types, 1 in 16 for dead types. Fixed colour, no biome tint.
- **Leaf pile.** Hardness 0, grass sound, not opaque, no collision, 1/64 block tall, replaceable. Ground: grass or dirt only (breaks otherwise). Tinted by biome grass colour. Flammable 30 / 60.
- **Red rock.** Hardness 1.5 and resistance 2.0 for all three types; pickaxe (wood tier); stone sound. Breaking any type drops red cobblestone (parity); the brick drops brick. Terrain generated in the mountain ridge biome.
- **Sapling.** Hardness 0, grass sound, plant material, not opaque. Grows on grass, dirt, mountain-ridge top, and farmed soil where Forestry soil is present (the tree leaves a grass-level block). Growth: needs light 9 or more above; 1 in 7 per random tick; first success sets the mark bit, second grows a tree. Bonemeal grows it immediately. Fuel: 100 furnace ticks.
- **Custom log.** Hardness 2.0, resistance 10 (vanilla log resistance times 5, rounded as the port chooses; see Decisions), wood material, axe level 0, flammable 5 / 5, log tag. Rings on the faces along its axis, bark on the others. Log turner: cycles axis up, east-west, north-south, up; type kept; wood sound at 1.55 pitch.
- **Quarter log (four corners).** Hardness 2.0, resistance 10.0, wood, axe level 0, flammable 5 / 5, log tag. One corner of a 2x2 trunk. Placement join: when placed, the corner changes once from same-type same-axis neighbours in the plane across the axis (rule in section 4.4). Log turner: axis cycles as the custom log; the corner changes only on the step back to up/down (SW -> NE -> NW -> SE -> SW over three turns). Drop: the same corner's item, same type (Decisions).
- **Quicksand.** Hardness 4.0, sand sound, sand material, opaque, no collision box (walkable into). Slows an entity inside like cobweb (Decisions). Mod creative tab.
- **Planks.** Hardness 2.0, resistance 5.0, wood, axe level 0, flammable 20 / encouragement 5, texture on all six faces. Shapeless recipes from logs (section 8). Ore tag: planks (wildcard metadata).
- **Wood slab (single) and double.** Hardness 2.0, resistance 5.0, axe level 0, flammable 20 / 5. Single is half height and transparent. Double drops two singles of its type. Single slab is a 150-tick furnace fuel. Ore tag: wood slab.
- **Wood stairs (3).** Copy the model planks' shape and sprite. Hardness and resistance copy the planks (2.0 / 5.0). Axe level 0, flammable 20 / 5. Ore tag: stairs, wood.
- **Red rock slab and double.** Hardness 2.0, resistance 10.0, pickaxe (wood tier). Red cobblestone uses cobblestone's sprite on all faces; red rock uses its sprite on top and bottom and a side sprite on sides; red rock brick its brick sprite.
- **Red cobblestone stairs, red rock brick stairs.** Copy the red cobblestone and red rock brick blocks (hardness and resistance from them). No stairs ore tag.
- **Red cobblestone wall.** Copies red cobblestone hardness and resistance. Pickaxe. Places a torch on top. Shape is the wall shape.

### 4.4 Quarter log join rule (placement only)

A neighbour counts only if its metadata matches (same type and same axis). The first match wins. Only the placed block changes.

- Up/down axis: north neighbour NW makes this SW, north NE makes SE; east neighbour NE makes NW, east SE makes SW; south neighbour SW makes NW, south SE makes NE; west neighbour NW makes NE, west SW makes SE.
- North-south axis: up neighbour NW makes SW, up NE makes SE; east NE makes NW, east SE makes SW; down SW makes NW, down SE makes NE; west NW makes NE, west SW makes SE.
- East-west axis: north SW makes SE, north NE makes NW; up NW makes SE, up NE makes SW; south SE makes SW, south NW makes NE; down SW makes NE, down SE makes NW.

Corner sprite table (atlas cell per side) is in the features file; the port draws its own sprites with the same layout.

## 5. Trees and generators

Tree shapes (all leaves replace air or leaves, trunk replaces air or leaves unless noted). Ground: grass or dirt becomes dirt under the base.

- **Acacia tree.** Height 6..9. Room check per layer, radius 0 at base, 2 in top two layers, 1 otherwise; only leaves, wood and grass/dirt tolerated. Canopy four layers, radius 4, 3, 2, 1 bottom to top; corners 50% except top layer.
- **Autumn tree.** Height 4..6. Crown radii 2, 2, 1, 1 bottom to top, corners 50% except top. Leaves one of the four autumn colours; trunk a birch-type log.
- **Big autumn tree.** Height limit 5..16; trunk 62% of the limit. Crown is leaf nodes on a random layer pattern, each a four-layer leaf column (radii 2, 3, 3, 2). Branch lines carry axis bits. Valid location: base on grass or dirt; trunk line clear, an obstruction at 6 or more shortens the tree, below 6 it fails.
- **Custom swamp tree.** Starts at the water column bottom; height 10..13; room radius 0, 1, 3, 3 layers; base on grass or dirt. Crown radii 3, 3, 2, 2. Vines hang from crown faces (1 in 4 per face, up to 4 blocks).
- **Fir tree.** Height 24..31; bare trunk j = 1..12 layers, max leaf radius 2..7; trunk 3 layers shorter at most. Crown grows a stepped spire. Leaves: fir leaves; trunk a spruce-type log.
- **Huge fir tree.** Height 32..47; 2x2 trunk (four corner logs, spruce-type); crown as the fir with 2x2 leaf cells; base 2x2 on soil.
- **Redwood tree.** Height 32..61; 2x2 trunk; crown radius 2..7 with the fir cap rule; room check fails only on leaves (logs and stone pass).
- **Legend oak.** Height 3..6 trunk, 2x2 trunk logs; branch length 15..39 in eight bend pairs, three branch walks per pair (primary, inside, inside small), secondary branches with 1/2 rise chance; leaf clusters at 1/3 or on the last step. Dirt 2x2 under the base.

Generators (per chunk unless stated):

- **Flower.** Autumn woods: two calls of autumn shrub (64 tries each) and two of toad stool in autumn woods, snowy rainforest, temperate rainforest, tundra. Green hills: three orange and three white calls (64 tries). Green swamplands: one hydrangea call (64), five root calls (10). Mountain ridge: 62 tiny cactus calls (10 tries). Savanna: 15 purple calls (64). Each try picks an offset up to 7 across and 3 vertically; a placed flower needs an empty cell and a valid ground.
- **Root.** 10 tries per call, column length 1 to 3 (1 about 61%).
- **Tiny cactus.** 10 tries, column rule as root. Ground: sand or the mountain-ridge top block. One block per try (Decisions).
- **Wasteland grass.** 128 tries; surface search from heightmap; grass placed on empty cells.
- **Cat tail.** Green swamplands only, 20 tries; empty cell with a water neighbour one block below; height 1.
- **Leaf pile.** Green swamplands, mountain ridge, redwood lush, woodlands: 2 calls, 128 tries each.
- **Legend oak.** Rarity 1 in 100 chunks in forest-like biomes (forested hills, forested island, rainforest, plus two base biomes); 1 in 1000 in two other base biomes.
- **Marsh.** Marsh biome only: 127 grass walks, 256 dirt walks per chunk. Walkers place into air cells beside a solid face (Decisions).
- **Mountain desert well.** Mountain desert only, 1 in 1000 chunks, a desert well above the heightmap.
- **Mountain ridge.** 1000 oasis tries per chunk (a disc of radius 2..6 around water converts sand, the two natural blocks and the ridge top to grass in a y band of 5); emerald ore 3..8 single blocks at y 4..31; silverfish-stone vein 7 tries of 8 blocks at y 0..63.
- **Vanilla-style flora.** Extreme jungle: 50 vine tries at y 64. Melon patch 1 in 48 chunks in extreme jungle, mini jungle, temperate rainforest and two other biomes; 64 tries.
- **Quicksand.** Mini jungle only, one attempt per chunk; pit 3x3 columns, 3 deep, needs a grass or sand floor and a 5x5 support ring.

## 6. Biomes (28 rows)

Ids 32 to 59 in config order (`<name>.id`). Config keys `<name>.enablegeneration` and `<name>.allowvillages` default true. A biome id of 0 is not generated and allows no villages. Each enabled biome allows player spawn and strongholds. The seven vanilla biomes (desert, extreme hills, forest, jungle, plains, swamp, taiga) have switches `vanilla.<name>.enablegeneration` and `vanilla.<name>.allowvillages`, default true.

T and R are the vanilla temperature and downfall. "copy" = the climate of the named family (forest T 0.7 R 0.8; swamp T 0.8 R 0.9; jungle T 1.2 R 0.9; taiga T 0.25 R 0.8; desert T 2.0 R 0.0). Precipitation: snow, rain, none. Map colour is the hex map colour. Trees are per chunk (or weight).

| id | biome | T | R | precip | map | top / filler | mobs (passive / hostile) | trees (weight) |
|---|---|---|---|---|---|---|---|---|
| 32 | Alpine | 0.0 | 0.1 | snow | 8DACC4 | stone / stone | wolf 8 / none | fir 100 |
| 33 | Autumn Woods | 0.7 | 0.8 | rain | F29C11 | grass / dirt | wolf 5 / none | four autumn kinds 90 each + big 10; oak 90 + big oak 10 |
| 34 | Birch Forest | 0.4 | 0.7 | rain | 62BF6C | grass / dirt | wolf 5 / none | oak 99, big oak 1, birch 9900 |
| 35 | Extreme Jungle | 1.2 | 0.9 | rain | 2C4205 | grass / dirt | chicken 10 / ocelot 2 | big oak 2, shrub 9, tall jungle 3, medium jungle 6 |
| 36 | Forested Hills | 0.6 | 0.8 | rain | default | grass / dirt | wolf 5 / none | oak 90, big oak 10 |
| 37 | Forested Island | 0.8 | 0.8 | rain | 62BF6C | grass / dirt | wolf 5 / none | oak 90, big oak 10 |
| 38 | Glacier | 0.0 | 0.0 | snow | 77A696 | snow block / ice | none / none | oak 90, big oak 10 |
| 39 | Green Hills | 0.6 | 0.9 | rain | 68C474 | grass / dirt | none / none | oak 90, big oak 10 |
| 40 | Green Swamplands | 0.7 | 0.9 | rain | 68C474 | grass / dirt | none / slime 1 | swamp 20, custom swamp 80 |
| 41 | Ice Wasteland | 0.0 | 0.1 | snow | 7DA0B5 | snow block / snow block | none / none | oak 90, big oak 10 |
| 42 | Marsh | 0.8 | 0.9 | rain | 0000FF | grass / dirt | none / none | oak 90, big oak 10 |
| 43 | Meadow | 0.5 | 0.5 | rain | default | grass / dirt | none / none | oak 90, big oak 10 |
| 44 | Mini Jungle | 1.2 | 0.9 | rain | 41D923 | grass / dirt | chicken 10 / ocelot 2 | swamp 100, oak 1, big oak 99 |
| 45 | Mountainous Desert | 2.0 | 0.0 | none | FA9418 | sand / sand | none / none | oak 90, big oak 10 |
| 46 | Mountain Ridge | 2.0 | 0.0 | none | C4722F | grass / dirt | none / none | oak 90, big oak 10 |
| 47 | Mountain Taiga | 0.0 | 0.8 | rain | 0B6659 | grass / dirt | wolf 8 / none | taiga 50, alternate taiga 100 |
| 48 | Pine Forest | 0.7 | 0.8 | rain | 469C7E | grass / dirt | wolf 5 / none | taiga 50, alternate taiga 100 |
| 49 | Rainforest | 1.1 | 1.4 | rain | 0BD626 | grass / dirt | none / none | birch 2, big oak 49999, oak 149997 |
| 50 | Redwood Forest | 1.1 | 1.4 | rain | 0BD626 | grass / dirt | none / none | redwood 100 |
| 51 | Lush Redwoods | 1.1 | 1.4 | rain | 4AC758 | grass / dirt | none / none | redwood 50, fir 50 |
| 52 | Savanna | 2.0 | 0.0 | rain | BFA243 | grass / dirt | none / none | acacia 100 |
| 53 | Shrubland | 0.4 | 0.6 | rain | 51B57D | grass / dirt | none / none | shrub 200 (0 to 2 extra), empty 100 |
| 54 | Snow Forest | 0.25 | 0.8 | snow | 5BA68D | grass / dirt | wolf 5 / none | oak 90, big oak 10 |
| 55 | Snowy Rainforest | 0.25 | 1.3 | snow | 338277 | grass / dirt | wolf 5 / none | big fir 200, fir 100 |
| 56 | Temperate Rainforest | 0.6 | 0.9 | rain | 338235 | grass / dirt | wolf 5 / none | big fir 200, fir 100 |
| 57 | Tundra | 0.0 | 0.0 | rain | 305A85 | grass / dirt | none / none | oak 90, big oak 10 |
| 58 | Wasteland | 2.0 | 0.0 | none | 9E7C41 | grass / dirt | none / none | oak 90, big oak 10 |
| 59 | Woodlands | 0.7 | 0.8 | rain | 85B53E | grass / dirt | wolf 5 / none | oak 90, big oak 10 |

Notes on the table:
- Snow Forest shows "oak 90" in the source column for trees; the source's tree line for that biome is the forest set (oak 90, big oak 10). Snow Forest and Snowy Rainforest use the taiga-family climate, so the taiga slot values stand (T 0.25, R 0.8) and are unverified.
- Mountain Taiga is T 0.0 (the source value), so its modern temperature is -0.6.
- Glacier and Ice Wasteland clear the passive list and keep the hostile list.
- Grass per chunk, flowers per chunk and other decorations are in section 6.1.
- Water colour multipliers: Mini Jungle 24B01C, Wasteland F08000. Every other biome uses the default water colour (FFFFFF).
- Wasteland decorations: dead bush 3; mountain desert: dead bush 2, reeds 50, cacti 10; marsh: grass 999 (clamped in port), reeds 10; tundra: flowers and grass none (not negative).

### 6.1 Decoration counts per chunk (non-default only)

Defaults: waterlily 0, trees 0, flowers 2, grass 1, dead bush 0, mushrooms 0, reeds 0, cacti 0, sand 1, second sand 3, clay 1, big mushroom 0.

- Alpine: trees 7, flowers 0, grass 0. Autumn woods: trees 9, grass 6, mushrooms 3. Birch forest: trees 7. Extreme jungle: trees 50, flowers 4, grass 25. Forested hills: trees 7, flowers 1, grass 5. Forested island: trees 7, grass 3. Green hills: flowers 1. Green swamplands: waterlily 4, trees 4, flowers 0, dead bush 0, mushrooms 8, reeds 10, sand 0, second sand 0. Marsh: grass 999 (clamp), reeds 10. Meadow: flowers 9, grass 12. Mini jungle: waterlily 12, trees 15, flowers 5, mushrooms 2, reeds 70, clay 3. Mountain desert: dead bush 2, reeds 50, cacti 10. Mountain ridge: grass 12. Mountain taiga: trees 10. Pine forest: trees 10. Rainforest: trees 7, grass 4. Redwood forest: trees 17. Lush redwoods: trees 17. Savanna: flowers 1, grass 17. Shrubland: flowers 3. Snowy forest: trees 8, flowers 1, grass 4. Snowy rainforest: trees 17, grass 16, mushrooms 2. Temperate rainforest: trees 17, grass 16, mushrooms 2. Tundra: flowers 0, grass 0, sand 0, second sand 0. Wasteland: dead bush 3. Woodlands: trees 8, grass 3.
- Decision: decoration counts are code-only (the config overwrite bug is dropped); tundra negative counts become 0.

## 7. Scarecrow

- **Item.** Right-click a block face (client does nothing). Places the scarecrow one block out on the clicked side at a random yaw; if the clicked block is a fence (wooden fence or nether brick fence), the scarecrow stands 0.5 higher. Stack is consumed unless creative. Break returns the item (Decisions).
- **Entity.** Living entity, default size 0.6 by 1.8, default health, no sounds, does not move. Looks at the nearest player and living entity within 50 blocks, and at the nearest entity of one watched class within 50 blocks; idle look-around. It does not scare or avoid mobs (parity; see Decisions).
- **Drops on death.** 3 sticks, 1 melon block, 1 pumpkin block. Fixed.
- **Model.** Texture 128 by 64. Post (leg) 2 by 30 by 2 units; body 8 by 8 by 8; head 6 by 6 by 6; arms a horizontal beam 31 by 2 by 2 with a 0.1 radian tilt. Rendered at 1.25 scale. No animation.
- **Recipe.** Section 8 (grid " p ", "sms", " s ": pumpkin, melon, stick).

## 8. Recipes

Ids are `snake_case`. Results are in items. "Gate" is the condition for adding.

Planks (shapeless, one per log, 4 planks): acacia log to 4 acacia planks; fir log to 4 fir planks; each fir quarter log (NE, NW, SE, SW) to 4 fir planks; redwood quarter log (NE, NW, SE, SW) to 4 redwood planks; oak quarter log (NE, NW, SE, SW) to 4 oak planks (vanilla oak planks). Gate: the matching log or quarter is registered.

Smelting, 0.15 xp each, to 1 charcoal: acacia log; fir log; four fir quarters; four redwood quarters; four oak quarters (vanilla oak quarter entries listed as oak quarter from the vanilla oak family).

Wood slab (shaped, 6 slabs, grid ppp): 3 acacia planks; 3 fir planks; 3 redwood planks.
Wood stairs (shaped, 4 stairs, grid "r ", "rr ", "rrr"): 6 planks of the type (acacia, fir, redwood).
Red rock slab (shaped, 6 slabs, grid rrr): 3 red cobblestone to red cobblestone slab; 3 red rock to red rock slab; 3 red rock brick to red rock brick slab.
Red cobblestone stairs (shaped, 4): 6 red cobblestone. Red rock brick stairs (shaped, 4): 6 red rock brick. Gate: the source ingredient is registered. No stairs tag for these two.
Red rock brick (shaped, 4 red rock brick, 2 by 2 red rock). Red rock (shapeless, 4 clay balls): 1 red cobblestone and 3 water buckets (see Decisions: the identity comes from the source table and is marked unverified).
Red rock smelting (0.1 xp): red cobblestone to red rock.
Red cobblestone wall (shaped, 6 walls, grid ppp, ppp): 6 red cobblestone.
Cracked sand (shapeless, 1 sand): 1 cracked sand and 1 water bucket.
Dye (shapeless): hydrangea to light blue dye (12); buttercups to orange dye (14); purple flower to purple dye (5); cala lilies to light gray dye (7).
Toad stool soup (shapeless, 1 mushroom soup): brown mushroom or red mushroom, 2 toad stool, 1 bowl. Two recipes.
Leaf pile block (shaped, 1 oak leaves): 3 by 3 leaf piles.
Log turner (shaped, 1): grid "ss", " s", "ss" with stick ore tag on s.
Scarecrow (shaped, 1): grid " p ", "sms", " s " with p = pumpkin block, m = melon block, s = stick. Gate: the scarecrow item is registered.
Paste (shapeless, 1 paste): 1 cactus block; or 4 tiny cactus. Smelting: paste to green dye (metadata 2), 0.2 xp.
Forestry: sapling plus biomass fermenter entries (800 cycles, 1.0x water, 1.5x juice, 1.5x honey) per sapling; carpenter entry: 3000 water, 10 cycles, a pattern of red cobblestone to 4 clay balls.
Thermal Expansion sawmill: acacia log to acacia planks; fir log and four fir huge corners to fir planks; four redwood corners to redwood planks; four oak corners to oak planks.

Count: 74 recipe rows (68 rows in the source table, with the 4-row smelting groups expanded).

## 9. Hazards and hooks

- Leaves decay, sapling growth with light, quicksand (slowdown and sinking), cattail, flowers, all placement only on the listed ground.
- Hooks: a per-block registration call with a fixed id, a tab, a tool, a sound, a sprite per face; a random tick for leaves, saplings, leaf piles, tall grass, flowers; a neighbour update for ground rules; a use handler for log turner, scarecrow and paste.
- Worldgen: biome and feature generators through the mod registry; biome lookups use the chunk's actual (x, z) (Decisions).

## 10. Uses from rekkit_core

- Named stacks (Element table), config ids, the creative tab, ore tags, the sound and tool types, the entity registration, shared lists for Forestry and BuildCraft facade entries. Missing core pieces: a sprite-per-face block helper and a leaves base type are needed; flag if not present.

## 11. Decisions (defaults chosen)

1. Vanilla or mod wood: the original's acacia (planks, slabs, stairs, log, leaves, sapling) is the mod's own tree set with its own sapling growth, leaf decay and colours; it is not the same thing as 26.4.1 vanilla acacia. Mod ids kept, no vanilla id used. Oak planks, oak quarter logs and the oak leaves in the leaf pile recipe use the vanilla oak entries.
2. Scarecrow: looks only, no mob avoidance (parity; the contract says it looks). Break returns the item (no accidental loss). Death drops: 3 sticks, melon, pumpkin.
3. Scarecrow fence offset: applies to both fence types on any clicked face (the source's precedence accident made one of them any face; the port keeps the intent of both fence types).
4. Recipe identities: scarecrow pumpkin (p) and melon (m), not hay (hay bales do not exist in 1.4.7). Toad stool soup: brown or red mushroom, toad stools, bowl to mushroom soup. Cracked sand: sand. Paste: cactus block. Toad stool soup output mushroom soup.
5. Clay recipe: 1 red cobblestone and 3 water buckets to 4 clay balls (confirmed in the source; the buckets come back empty).
6. Cat tail item stack 64 (instruction), not the constructor's 95.
7. Quicksand slows like cobweb.
8. Quarter log drop: each corner drops its own item of the same type (the source always dropped the south-east corner's item).
9. Red rock: breaking drops red cobblestone for every type except the brick (parity; noted, not changed).
10. Log turner turns only this mod's logs (custom and quarter). Vanilla logs are out of scope (source oddity).
11. Tiny cactus: one block per try (parity).
12. Biome lookup: uses the chunk's real (x, z) (source used x twice in five generators).
13. Decoration counts are code-only; config overwrite dropped; tundra negatives to 0; marsh grass 999 clamped to 128 per chunk.
14. Marsh walkers: place into air cells beside a solid face. The source tests whether the cell is occupied in the way the placement needs; the port keeps the intent.
15. Marsh grass walker: places a grass block with face bits (the source places the grass block id with per-side bits); marked unverified and checked in game.
16. Stairs and walls copy the hardness and resistance of their model block (the source gives none).
17. Cat tail and marsh: keep the original sprite layout (cells listed in the features file).
18. Leaf pile 3 by 3 recipe result: oak leaves block (source identity).
19. Autumn leaves colour: base default. Autumn leaves apple drop: apple item (resolved).

## 12. Open

- Snow Forest and Snowy Rainforest copy a taiga-family slot (values T 0.25, R 0.8). Their grass and foliage hex values need the vanilla colour maps.
- Grass and foliage hex colours for the biome map column (table gives the map colour only).
- Mountain desert copies an unresolved desert-hills slot (values T 2.0, R 0.0 used).
- Marsh grass walker's placed block (section 11.15).
- Legend oak diagonal bend table (source lines 300 to 330 unread for two rows).
- Forestry API version check and whether Forestry's backpack list names are current.
- Exact sprite cell maps (atlas base indices) are in the features file's notes; the port draws its own art.
- Tundra precipitation is listed as rain (no snow flag); check at T 0.0 in game.

## 13. Design of the port (final registry; wins over section 3)

One block per variant; the original's metadata is only a note. 54 blocks, 3 items, 1 entity.

- Leaves: `brown_autumn_leaves`, `orange_autumn_leaves`, `purple_autumn_leaves`, `yellow_autumn_leaves`, `fir_leaves`, `redwood_leaves`, `acacia_leaves`.
- Saplings: `brown_autumn_sapling`, `orange_autumn_sapling`, `purple_autumn_sapling`, `yellow_autumn_sapling`, `fir_sapling`, `redwood_sapling`, `acacia_sapling`. Fir grows alone (small) or as 2x2 (huge); redwood only as 2x2.
- Logs: `fir_log`, `acacia_log` (axis). Quarter logs: `redwood_quarter_log`, `fir_quarter_log`, `oak_quarter_log`, each ONE block with the states `corner` (nw, ne, sw, se) and `axis` (x, y, z). One item per wood; placing picks the corner by the join rule of 4.4. The original dropped the same corner's item for all four, so one item changes nothing for the player.
- Wood set for redwood, fir, acacia: `<wood>_planks`, `<wood>_slab`, `<wood>_stairs`. Double slabs are the slab's own double state.
- Red rock: `red_rock`, `red_cobblestone`, `red_rock_bricks`, `red_rock_slab`, `red_cobblestone_slab`, `red_rock_brick_slab`, `red_cobblestone_stairs`, `red_rock_brick_stairs`, `red_cobblestone_wall`.
- Plants: `autumn_shrub`, `hydrangea`, `buttercup`, `purple_flower`, `tiny_cactus`, `root`, `toadstool`, `calla_lily`, `brown_grass`, `short_brown_grass`, `dead_grass`, `tall_dead_grass`, `dead_yellow_grass`, `cat_tail`, `leaf_pile`.
- Ground: `cracked_sand`, `quicksand`.
- Items: `log_turner`, `scarecrow`, `cactus_paste`. Entity: `scarecrow`.
- Acacia names equal vanilla's but the tree, colours and growth are the original's own: mark them `not_vanilla` and `not_shared`.

World:
- Biome ids: `alpine`, `autumn_woods`, `birch_forest`, `extreme_jungle`, `forested_hills`, `forested_island`, `glacier`, `green_hills`, `green_swamplands`, `ice_wasteland`, `marsh`, `meadow`, `mini_jungle`, `mountainous_desert`, `mountain_ridge`, `mountain_taiga`, `pine_forest`, `rainforest`, `redwood_forest`, `lush_redwoods`, `savanna`, `shrubland`, `snow_forest`, `snowy_rainforest`, `temperate_rainforest`, `tundra`, `wasteland`, `woodlands`.
- One Overworld biome region, weight 10 (as common as vanilla's layout), covering every climate: vanilla ocean, beach and river biomes at low continentalness, ours inland. The land's height follows the climate, not the biome, so mountain biomes sit at low erosion, islands at the coast, flat ones at high erosion.
- Rainfall above 1.0 is written as 1.0.
- Trees are Rust feature types; one shared `src/trees` module builds each tree as a list of blocks, used by world generation and by saplings alike.
- Player notes: an existing world gets the biomes only through Edit World, Use Installed Biome Regions.
