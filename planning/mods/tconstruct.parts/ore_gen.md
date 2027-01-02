# tconstruct: ore generation (veins, gravel veins, oreberry bushes, slime islands, slime trees)

Source: TConstruct 1.7.10 build 991 (decompiled). Numbers read from the code and the default config values in the config class (`PHConstruct`). Config keys are listed so a config layer can expose them; the defaults are the playable values.

Registry names used by the world blocks (from the block registration): slag ore is registered as `SearedBrick` (metadata 0-5, ore types by meta), gravel ore as `GravelOre`, oreberry bushes as `ore.berries.one` and `ore.berries.two`, slime blocks as `slime.gel`, `slime.grass`, `slime.grass.tall`, `slime.leaves`, `slime.sapling`, the slime fluid as `liquid.slime`. Ids in the port: `ore_slag`, `ore_gravel`, `ore_berries_one`, `ore_berries_two`, `slime_gel`, `slime_grass`, `slime_grass_tall`, `slime_leaves`, `slime_sapling`, `slime_pool` (block ids belong to the blocks part; this part only places them).

Generation runs per chunk in three hooks: the overworld ore hook (underground veins, oreberry bushes, slime islands), the terrain populate hook (surface gravel veins), and the nether hook (cobalt and ardite). Overworld ore generation is skipped on flat world type unless the flat-ore config is set. Slime islands are skipped on flat worlds unless the flat-island config is set.

Vein mechanics: a vein is a sphere-ish blob (the standard minable vein) of `size` blocks grown along a random diagonal. It replaces only the host stone (underground) or the listed replace blocks (surface).

## Underground ore veins (overworld, replaces stone)

Each chunk runs `density + 1` attempts per ore (the loop is inclusive). Each attempt picks a random x and z in the chunk, and a random y in [min, max).

- Copper ore (slag meta 3): vein size 8, density 2 (3 attempts), y 20 to 59.
- Tin ore (slag meta 4): vein size 8, density 2 (3 attempts), y 0 to 39.
- Aluminum ore (slag meta 5): vein size 6, density 3 (4 attempts), y 0 to 63.
- Extreme hills biomes (both names): the underground pass runs twice per chunk.
- No iron or gold underground: iron and gold come from gravel and bushes only.

## Surface gravel veins (overworld, replaces the surface)

Per chunk, with chance 1 in `rarity` (a random draw equal to zero), one attempt at a random x and z. Y is found by scanning down from sea level + 64 (128) to sea level - 30 (34) for the first dirt or grass top with air above; if none is found the attempt is dropped. The vein size is randomized each time: size n gives `n*2/5 + rand(n*3/5)` blocks, so it runs about 40% to 100% of n.

- Iron gravel (gravel meta 0): n 12, rarity 1 in 400.
- Gold gravel (meta 1): n 20, rarity 1 in 900.
- Copper gravel (meta 2): n 12, rarity 1 in 100.
- Tin gravel (meta 3): n 12, rarity 1 in 100.
- Aluminum gravel (meta 4): n 12, rarity 1 in 50.
- Cobalt gravel (meta 5): n 30, rarity 1 in 2000.
- Replace list: stone, grass, dirt, water, sand, gravel and one more block (the last one is not identified in this pass; open question). Each gravel vein's replace list is the same default list.

## Nether ore veins (nether dimension, replaces netherrack)

- Cobalt ore (slag meta 1): vein size 3. Per chunk, `density` attempts at y 32 to 95, and `density` attempts at y 0 to 127. Density 8 by default (config key: nether ores density, or the separate cobalt and ardite densities).
- Ardite ore (slag meta 2): vein size 3, same attempt pattern, density 8 by default.

## Oreberry bushes (overworld, ground level, bushes sit in air above the host)

Each bush family gets one chance per chunk, then `density` attempts at a random x and z. Each attempt searches a y range for a free air block above a solid block; no free space means no bush.

Bush shape from one draw in [0, chance): value 11 gives a medium node (a 3x3x3 cluster, each cell 1 in 4, plus a small node at the centre), values 5 to 10 give a small node (the centre plus each of four neighbours at 1 in 2, and the block above at 1 in 2), values 0 to 4 give a tiny node (centre plus neighbours at 1 in 4). Medium nodes need chance 12 or more; the gold bush (chance 6) never makes one.

- Iron berries (berries one, meta 12): chance 1 in (rarity 5 + 1) per chunk. Density 1. Start y sea level - 32 (32), search up to sea level (64). Node chance value 12.
- Gold berries (berries one, meta 13): chance 1 in 9 per chunk. Density 1. Start y 16, search up to 32. Node chance value 6.
- Copper berries (berries one, meta 14): chance 1 in 4 per chunk. Density 2. Y 20 to 60. Node chance value 12.
- Tin berries (berries one, meta 15): chance 1 in 4 per chunk. Density 2. Y 0 to 40. Node chance value 12.
- Aluminum berries (berries two, meta 12): chance 1 in 3 per chunk. Density 2. Y 0 to 60. Node chance value 14.
- Silver berries (berries two, meta 13): chance 1 in 6 per chunk (essence bush rarity 6). Density 1 (silver bush density). Start y sea level - 16 (48), search up to 32. Node chance value 8.

## Slime islands (overworld, floating over the terrain)

Chance 1 in 1450 per chunk (config: slime island rarity), and only in dimensions not on the blacklist. One island generator is registered; it makes blue slime islands only.

Island footprint: an ellipse with x radius 20 to 32 and z radius 20 to 32 (both random). Centre height is 50 + the chunk's ground height + rand(50), so islands float 50 to 99 blocks above the ground line.

Layers, bottom up:
1. Body: 13 layers (y 0 to 12) of the crafted soil (`TinkerTools.craftedSoil`, metadata 5) inside the ellipse.
2. Underside: from 8 blocks below the body's base down, a stalactite trim: a block is removed where any of four under-neighbours is not soil, or with 3 in 100 chance (the random chance is 2, so a draw of 0 to 2 out of 100 keeps it).
3. Rim trim: 3 layers of the body's lower part, a block is removed where a below-neighbour is not soil.
4. Top: every soil block under air gets slime grass (`slime_grass`).

Then: the slime pool (below), 128 tall slime grass tufts on the top surface, and 3 slime trees at random points in the footprint, trunk base 3 blocks above the island's top layer.

Note on the body: the body's layer thickness is set by two constants (the top height 12 and a trim height of 3); together they make the 13-layer body above. The underside cut starts 8 below the trim line.

## Slime pool (inside each island)

Built at the centre of the footprint (x and z centre, y the island's top level minus 4 for the pool's base). It is a union of 4 to 7 random ellipsoids in a 16 by 8 by 16 volume. Blocks inside the volume below y 4 become slime fluid (the blue slime fluid); blocks above y 4 become air. The pool is rejected (no pool at all) if any blocks would fall in a solid volume at y 4 or above, or a non-solid, non-fluid block sits below y 4 at the rim.

Surface gel: on the fluid surface, the edge blocks become slime gel (blue, metadata 2) with 1 in 2 chance above y 4, always below y 4 for blocks with a solid base.

Shortcut in the source: the pool is always generated at the island centre; the rejection rule keeps islands with blocked centres from getting a pool. Kept as is.

## Slime trees (on islands and grown from saplings)

Trunk height: 5 to 8 (5 plus rand 0 to 3). Trunk blocks are slime gel (wood metadata 0 on islands; wood metadata 1 for trees grown from a sapling). The trunk replaces air, existing leaves and nothing else.

Canopy: 4 diamond layers (Manhattan radius 1 to 4 from the top), made of slime leaves (metadata 0), with the four cardinal tips at the third layer and a 4-block notch cut out at the trunk's sides at the top. Trees only grow where the soil under them is craft soil or slime grass with air above, and the column is clear of other blocks (checked from the trunk base up to the canopy).

Sapling growth uses the same tree with notify on (block update at flag 3) and a fixed height (5 plus rand 0 to 3, range 4). The island trees use notify off and search for ground downwards from their start point.

## Attributes (what the mod must do)

- Underground veins generate with the sizes, counts and heights above, once per chunk, in the overworld only.
- Gravel veins generate on the surface with the sizes and rarities above, and vanish when no dirt or grass top is found.
- Nether veins generate at the two height bands above in the nether only.
- Oreberry bushes generate on the ground with the node shapes above and never replace a solid block.
- Slime islands appear at 1 in 1450 chunks, blue only, with the body, underside, slime grass top and tufts above.
- Slime pools sit in the island centre and are skipped when the centre is blocked.
- Slime trees grow on islands (3 per island) and from saplings.

## Open questions (decided here)

- Replace list for gravel: the default list has one block whose identity is not resolved in this pass (listed as "one more block" above). Decision: treat it as stone when building the list; the test-smith contract confirms the name. Recorded in the ticket descriptions.
- Biome name check uses string equality in the source. Decision: match the two Extreme Hills biome names exactly as the source does.
- Slime sapling tree wood metadata 1 is a separate gel variant; the blocks part owns the variant's name. Decision: keep both metadata values; the blocks worker names them.
- Only the blue slime island is registered here; other slime colours are not generated by this part.
