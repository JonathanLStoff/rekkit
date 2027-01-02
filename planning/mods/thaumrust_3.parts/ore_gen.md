### Biome aura data

`CommonProxy#registerBiomes`, stored by `ThaumcraftApi#registerBiomeInfo(biome, aura, aspect, greatwood, silverwood)`. The aspect's element (`EnumTag`) picks the infused stone: air 1, fire 2, water 3, earth 4, vis 5.

| Biome (1.4.7) | Aura | Aspect, element | Greatwood flag | Silverwood flag |
|---|---|---|---|---|
| beach | 400 | wind, air | no | no |
| desert, desert hills | 300 | fire, fire | no | no |
| extreme hills | 500 | rock, earth | no | no |
| extreme hills edge | 600 | rock, earth | yes | yes |
| forest, forest hills | 700 | wood, earth | yes | yes |
| frozen ocean, frozen river | 400 | cold, water | no | no |
| hell | 300 | evil, vis | no | no |
| ice mountains | 300 | cold, water | no | no |
| ice plains | 300 | cold, water | no | yes |
| jungle | 800 | plant, earth | no | no |
| jungle hills | 800 | plant, earth | no | yes |
| mushroom island and shore | 1000 | fungus, earth | no | no |
| ocean | 500 | water, water | no | no |
| plains | 600 | wind, air | no | yes |
| river | 500 | water, water | yes | yes |
| sky (the End) | 500 | wind, air | no | no |
| swampland | 700 | water, water | no | no |
| taiga, taiga hills | 700, 600 | wind, air | yes | no |

Any other biome: aura 200, the unknown aspect (element air), no trees.

**Quirk:** `generateGreatwood` asks `getBiomeSupportsSilverwood`, not `...Greatwood`. So in the original both trees grow in the biomes with the silverwood flag, and taiga has neither. The port keeps this (the person, 2026-12-27).

### Ore veins

`ThaumcraftWorldGenerator#generateSurface`, per overworld chunk:

- **Cinnabar Ore:** 15 tries, one block each, x and z anywhere in the chunk, y 0 to a fifth of the world's height (`random(height / 5)`), only where the block is stone-replaceable.
- **Amber Bearing Stone:** 15 tries, one block each, 5 to 29 blocks below the surface height, stone-replaceable only.
- **Infused stone:** 8 vanilla ore veins of size 4, y 0-59. Each picks one of the five elements evenly; one time in three it takes the biome's element instead ("Biome aura data"). Dull Infused Stone is never generated.

These also run on flat worlds. None generate in the Nether. The heights stay the original's; they are not stretched to the deeper modern world.

### Greatwood tree

`WorldGenGreatwoodTrees`, the vanilla big-oak algorithm with other numbers, run twice, the second time starting at the top of the first. Chance per chunk: 1 in 20 when the silverwood roll (1 in 100) failed; not on flat worlds.

- Trunk 2x2. Height limit 8 + random(8), attenuation 0.618, branch density 1.0, branch slope 0.38, leaf density 1.5, leaf distance 4, scale width 1.25 for the first tier and 1.66 for the second.
- All four trunk columns need grass or dirt below (ids 2 and 3) and a free column; a blocked one shortens the tree, under 6 it fails.
- **Spider tree, 1 in 8** (world generation only): a cave spider spawner one below the base, a chest with dungeon loot two below, and 50 tries for a cobweb touching greatwood leaves or logs, from 7 west and north to 6 east and south, 0-9 up.

**Corrected from the Java (2026-12-27, fourth round):** The placed feature's id is `thaumrust_3:greatwood_tree`, its 1 in 8 spiders included.

### Silverwood tree

`WorldGenSilverwoodTrees`, the same algorithm run three times, each on top of the last. Chance per chunk: 1 in 100; not on flat worlds.

- Trunk 1x1, height limit 5 + random(5) per tier, attenuation 0.618, branch density 1.0, branch slope -0.3, leaf density 1.5, leaf distance 4, scale width 1.0.
- When it grows in world generation (`ThaumcraftWorldGenerator#generateSilverwood`): a pure node of level 200-399 one above the base, and a Shimmerleaf patch around it.

**Corrected from the Java (2026-12-27, fourth round):** The placed feature's id is `thaumrust_3:silverwood_tree`, its pure node and shimmerleaf included.

### Shimmerleaf and Cinderpearl patches

`WorldGenCustomFlowers`: 18 tries at up to 7 blocks sideways and 3 up or down, in air on grass or sand.

- **Shimmerleaf:** only around a silverwood tree as it generates. It is the plant's only source in the world.
- **Cinderpearl:** 1 chunk in 30, when the chosen column's biome has sand on top and a temperature over 1.0; not on flat worlds.

**Corrected from the Java (2026-12-27, fourth round):** The cinderpearl patch's feature id is `thaumrust_3:magical_flower_patches`.

### Aura node placement

`ThaumcraftWorldGenerator#generateAura`, overworld and Nether, once per new chunk that got no node from a mound, hilltop or structure:

- 1 chunk in `node_rarity` (23), at a random column. Start at the first uncovered y (one up if air), then rise 0-5, and again by the same amount (0-4 when it was 5), each only if that spot is air.
- Nothing if any node is within 64 blocks.
- Level: half the biome's aura plus random up to the other half. Type: normal; 1 in `special_node_rarity` (75) is pure, dark or unstable, evenly.
- **Totem under it:** 1 in 6, 1 in 2 in the Nether or for a special node. From the surface (down through leaves to grass, and through snow or tall grass), on grass, sand, dirt, stone or netherrack with 2 blocks of air: an Obsidian Tile replaces the ground and 1 to 4 Obsidian Totems stand on it; from the second on, 1 in 4 to stop.
- **Structure node:** before it, the game's scattered-feature finder (`adp`) is asked for the nearest one from the chunk's middle: a desert or jungle temple or a witch hut. When it gives one, a normal node of level 800-999 is put 3 above the surface at its place.

Port: world generation has no Host. Everything that makes or asks for a node runs from `chunk_load` with `new` ("Engine support"), in the original's order: silverwood, mound or hilltop, structure node, random node.

**Corrected from the Java (2026-12-27):** Totems need one block of air above, not two, and the roll to stop starts after the second. As in the original no totem stands in the Nether: it looks one block below the surface (ThaumcraftWorldGenerator:81, :97-111).

### Hilltop stones

`WorldGenHilltopStones`: 1 in 3 of the chunks that did not roll a mound, when no unstable node is within 250 blocks and the site fits; not on flat worlds.

- **Site:** y 85 or higher; five points, as (x, z) from the centre: (-2, -2), (0, 0), (2, 0), (2, 2), (0, 2), each at most 2 blocks below air, on a valid ground block (`#GetValidSpawnBlocks`) or on snow or tall grass over one.
- **Platform:** 7x7 without its corners, at the surface y; each block evenly Obsidian Tile or mossy cobblestone. Air, snow and plants up to 4 below are filled with the biome's top block.
- **Pillars:** eight, on the platform's edge one block either side of the middle of each side: Obsidian Totems 2 to 4 high (from the second on, even odds to stop). Unless the biome's `c()` is true (taken to mean snowy; obfuscated, confirm), vines hang from the top, 1 in 3 per side.
- **Middle:** a wisp spawner at the platform's y, an Obsidian Tile on it, a chest on that, with dungeon loot rolled twice and 1 time in 10 one of the five elemental tools.
- **Node:** unstable, level 400-599, 5 above the platform.

### Burial mound

`WorldGenMound`: a chunk whose seeded random (`957234911`) gives 0 of 100, when no dark node is within 250 blocks and the site fits; not on flat worlds. A mound 19x16x19 (x, y, z) whose origin is 9 below the surface.

- **Site:** centre and four corners, each at most 2 blocks up to air, on a valid ground block or on snow or tall grass over one.
- **Blocks:** about 2,450 single placements. `scripts/convert_mound.py --mod-id <id> --out <the .nbt>` turns them into the structure template `burial_mound`; a person approved it (2026-12-27). Never read the class.
- **Three chests:** (9, 1, 7) with the jungle temple loot, (9, 1, 11) with the stronghold library loot, (10, 1, 9) with the mod's own table `chests/burial_mound`: the vanilla dungeon table, plus 1 time in 20 one of the five elemental tools.
- **Spawners:** skeleton at (4, 5, 4), zombie at (4, 5, 14).
- **Node:** dark, level 400-599, at (9, 8, 9) from the origin, the middle of the mound.
