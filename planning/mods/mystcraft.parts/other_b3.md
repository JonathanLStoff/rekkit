# mystcraft: other_b3 (age symbols: colour, horizon, terrain, lighting, lakes, structures, obelisks, tendrils, skylands)

Source: the 1.4.7 build (0.10.1.00), symbol classes under the generation symbols folder, the shared terrain base, the tendril cave generator, registrations in the symbol data initializer, poem words in the poem data table, rarity in the rarity data table. Instability providers are in other2_a and are not repeated here.

Vanilla classes (the lake shape, mineshaft, stronghold and nether fortress generators, and the block table) are not in the decompiled tree. Where a row says "vanilla", the behaviour is from the 1.4.7 vanilla code as recalled, not read here; it is marked so a coder can verify it. Block fields are given by their original name where the block identity is not resolved; the identities that are resolved are marked resolved.

Skipped (already written up): symbol_Ravines and symbol_Caves (structure_gen, caves and ravines), symbol_HugeTrees and symbol_StarFissure (ore_gen), symbol_GlowStoneCrystals (ore_gen, identifier CryFormGlow), and the weather symbols (other2_a). Not in this pass: ModifierHorizonColor, the star symbols (StarsDark, StarsNormal, StarsEndSky), the moon and sun symbols, and the biome controller symbols.

Rule for every row: "Rarity" is the value in the rarity data table; a symbol with no entry there is 1.0 (the default), marked "default". Instability cost is what the symbol adds to the age's instability when the age is built; 0 when it adds none. Consumes is the modifier or block slot the symbol pops from the modifiers before it (the symbol's own setup reads it first).

Block identities resolved in this pass: the sea block default is still water (resolved); obelisk block is obsidian (resolved); lake and lava lake blocks are still water and still lava (resolved from the populator registrations and the other planning notes). Not resolved: the terrain fill default (field amq.w), the bedrock field (amq.C, presumed bedrock), the tendril default filler (field amq.M), the obelisk base-exclusion block (field aV), and the carve-allowed set used by tendrils (three fields). Each is listed under Open items.

## Colour and horizon symbols

| symbol id | display name | what the player gets in the age | rarity | instability cost | poem words | consumes from the modifiers before it |
|---|---|---|---|---|---|---|
| color_fog | Fog Color | fog colour taken from a colour gradient; with no gradient, one colour; with neither, pale blue (0.75, 0.85, 1.0) | 0.98 | 0 | Image, Entropy, Weave, Explore | gradient (else one colour modifier) |
| color_sky | Sky Color | sky colour from a gradient; with neither a gradient nor a colour, white | 0.96 | 0 | Image, Celestial, Weave, Harmony | gradient (else one colour modifier) |
| color_sky_night | Night Sky Color | night sky colour; a colour modifier is used only when no gradient is given; with neither, white | 0.92 | 0 | Image, Celestial, Weave, Contradict | gradient, else one colour modifier |
| hide_horizon | Hide Horizon | horizon set to 0, horizon not drawn, void not drawn | 0.84 | 0 | Celestial, Inhibit, Image, Void | none |

Decisions:
- The fog and sky colour symbols take a gradient first and fall back to a single colour. Fog's fallback is pale blue, sky's and night sky's fallback is white; this is kept from the original.
- Night sky does not fall back to a colour when no gradient is given (only sets a colour when the gradient is empty); the original's behaviour is kept.

## Terrain generator symbols

Every terrain generator replaces the age's ground. Terrain and sea block slots are taken from the modifiers before it. The generators share one base: per 16x16 column, a 4-block-wide noise grid is interpolated to single blocks in 8-high and 4-wide steps; each block is solid where the noise is positive, else the sea block below sea level, else air; bedrock is written at the bottom where the layer is at or below a random 0 to 4 value (for generators that keep bedrock).

| symbol id | display name | what the player gets in the age | rarity | instability cost | poem words | consumes from the modifiers before it |
|---|---|---|---|---|---|---|
| terrain_gen_normal | Normal Terrain | noise terrain with overworld-style hills and sea; bedrock layer at the bottom | 0.93 | 100 per block taken (terrain block and sea block, each times the block's instability factor) | Terrain, Form, Tradition, Flow | TERRAIN block (optional), SEA block (optional) |
| terrain_gen_flat | Flat Terrain | flat terrain: bedrock, then fill, then sea up to sea level, then air | 0.64 | 100 per block taken (times the block's instability factor) | Terrain, Form, Inhibit, Motion | TERRAIN block (optional), SEA block (optional) |
| terrain_gen_nether | Nether Terrain (display name "Cave World") | noise terrain with a ceiling and floor near the top and bottom; cloud height 200, horizon 128, sea level 32 | 0.56 | 100 per block taken (times the block's instability factor) | Terrain, Form, Constraint, Entropy | TERRAIN block (optional), SEA block (optional) |
| terrain_gen_end | End Terrain (display name "End World") | noise terrain of the end type; horizon 0, sea level 49; sea block is air when absent | 0.73 | 100 per block taken (times the block's instability factor) | Terrain, Form, Ethereal, Flow | TERRAIN block (optional), SEA block (optional) |
| terrain_gen_void | Void Terrain | no terrain at all; cloud height 0, horizon 0, horizon and void not drawn | 0.73 | 0 | Terrain, Form, Infinite, Void | none |

There is no amplified terrain generator in this build: the only generators are the five rows above.

Flat terrain, exact layer rule (read): layer 0 is bedrock; layers 1 up to (average ground level minus 1) are the TERRAIN block (default fill, see Open items); layers from average ground level up to and including sea level are the SEA block; everything above is air. Average ground level and sea level come from the age controller (the controller's own defaults are not read in this pass).

Normal, nether and end terrain: the noise and the block choice are as in the shared base; the per-generator differences are:
- Normal: noise scales 684.412 horizontal and 684.412 vertical for the two main noises, 684.412/80 and 684.412/160 for the blend noise; biome-weighted height; the top 4 layers taper to -10 over 3 layers (so the ceiling is smooth, not stepped); bedrock on. Sea level is the controller's.
- Nether: scales 684.412 horizontal and 2053.236 vertical; the column has a cosine ripple of amplitude 2 over 3 full periods, minus a cubic penalty of 10 within 4 layers of the bottom; the top 4 layers taper to -10 over 3 layers; bedrock on; cloud height 200, horizon 128, sea level 32.
- End: horizontal scale 1368.824 and vertical scale 684.412 for the main noises; the column's base height is 100 minus 8 times the distance from the origin, capped at +80 and floored at -100; from layer height/2 - 2 upward the density ramps to -3000 over 64 layers (a hard ceiling); the bottom 8 layers ramp to -30; bedrock off; horizon 0, sea level 49; sea block air when absent.

Decisions:
- Instability of a taken block is its per-block value times the block's instability factor (the factor is read from the block, not fixed here). Terrain-block and sea-block costs are the original's 100 each.
- Absent SEA block: Normal, Flat and Nether keep their default sea block, which is water (resolved), and add no instability for it. End sets the sea block to air (resolved). This is kept as the original.
- Absent TERRAIN block: the default fill (field amq.w) is used; no instability is added.

## Lighting symbols

Each lighting symbol registers one lighting controller. The brightness table is indexed by block light level 0 to 15 and is built from one curve: with f1 = 1 - level/15, base(level) = (1 - f1) / (3 f1 + 1). Values of base at levels 0, 7, 15 are 0, 0.1795, 1.

| symbol id | display name | what the player gets in the age | rarity | instability cost | poem words | consumes from the modifiers before it |
|---|---|---|---|---|---|---|
| lighting_normal | Normal Lighting | the table is base(level); the light level passes through unchanged | 0.93 | 0 | Ethereal, Dynamic, Cycle, Balance | none |
| lighting_dark | Dark Lighting | table is base(level) / 2 (max 0.5); light level is halved (integer division) before the lookup | 0.81 | 0 | Ethereal, Void, Constraint, Inhibit | none |
| lighting_bright | Bright Lighting | table is 0.25 + 0.75 * base(level) (floor 0.25, max 1); light level becomes level + (15 - level) / 2 (integer) | 0.75 | 0 | Ethereal, Power, Infinite, Spur | none |

Worked values (table value at the level after the scale step): Dark at level 15 reads table[7] = 0.0897; Bright at level 0 reads table[7] = 0.3846 and at level 15 reads table[15] = 1.0. The order in which the engine applies the scale and the table is the engine's (not changed here).

## Land, lake and structure symbols

| symbol id | display name | what the player gets in the age | rarity | instability cost | poem words | consumes from the modifiers before it |
|---|---|---|---|---|---|---|
| lakes | Lakes | water lakes placed by a populator | default 1.0 | 0 | Nature, Flow, Static, Nurture | none |
| lava_lakes | Lava Lakes | lava lakes placed by a populator | default 1.0 | 0 | Nature, Flow, Static, Energy | none |
| obelisks | Obelisks | obsidian obelisks placed by a populator | default 1.0 | 0 (100 when more than 8 obelisk symbols count, as the modifier reads) | Civilization, Resilience, Static, Form | none |
| mineshafts | Mineshafts | vanilla mineshafts: carved by a terrain modifier, populated by a populator | default 1.0 | 0 (100 when the count is above 3) | Civilization, Machine, Motion, Tradition | none |
| strongholds | Strongholds | vanilla strongholds: carved by a terrain modifier, populated, located by a feature locator for the name "Stronghold" | default 1.0 | 0 (100 when the count is above 3) | Civilization, Wisdom, Future, Honor | none |
| nether_fort | Nether Fort (display name "Nether Fortress") | vanilla nether fortresses: carved by a terrain modifier, populated, located by a feature locator for "Nether Fortress" | default 1.0 | 0 (100 when the count is above 3) | Civilization, Machine, Power, Entropy | none |
| skylands | Skylands | floating land cut from whatever terrain is below; cloud height 42.5; horizon 0 | default 1.0 | 0 | Terrain, Transform, Void, Elevate | none |
| tendrils | Tendrils | cave tunnels cut through the ground; the cave filler is the STRUCTURE block's identity and metadata when given, else the default filler | default 1.0 | 10 times the structure block's instability factor, when a structure block is taken (100 when the symbol count is above 10) | Terrain, Transform, Growth, Flow | STRUCTURE block (optional) |

Lakes (read): each chunk runs one roll: 1 in 4 chances, and only when the populator's flag is false. The lake centre is at the chunk origin plus 8 plus a random 0 to 15 on each horizontal axis (so it can fall in the next chunk), and the height is a random 0 to 255. A water lake (block: water, still) is placed there with the vanilla lake shape (vanilla, recalled: a 16 by 8 by 16 box of 4 to 7 overlapping ellipsoids, filled with the liquid up to the box's middle and the ground around it kept; the shape is the vanilla one).

Lava lakes (read): one roll per chunk: 1 in 8, only when the flag is false. Same horizontal placement as lakes. Height = random(random(248) + 8), so most lakes are low and the top is near 255. The lava lake is placed only when the height is below sea level, or on a further 1 in 10 roll otherwise. The lake block is lava, still; the shape is the vanilla lake shape (vanilla, recalled, as above).

Obelisks (read): one roll per chunk: 1 in 128 chances. The obelisk's corner is at the chunk origin plus 8 plus random 0 to 15 on each horizontal axis. Its base height is the surface height at that column (the top non-air block). The base is searched downward from surface + 1: at each level a 4 by 4 pad of obsidian is laid; the search stops at the first level where all 16 blocks directly below the pad are supported (not air, not the excluded base block, not water or lava), or at level 0. The pillar is then a 2 by 2 column of obsidian, 12 high, starting at surface + 1, at the pad's centre (offset 1 to 2 on each axis). Obsidian is the obelisk block (resolved).

Mineshafts, strongholds, nether fortresses (vanilla, recalled; the generator classes are not in the tree): each is a vanilla structure started from the chunk. The terrain modifier carves the structure in the world for the chunk, and the populator places the pieces that start in the chunk.
- Mineshaft: vanilla 1 in 100 chance per chunk, plus the vanilla minimum distance from origin. The 26.4.1 equivalent is the vanilla mineshaft structure in the age's structure set `mineshafts` (random spread, about 1 per 250 chunks on average; verify against the 26.4.1 data pack).
- Stronghold: vanilla stronghold placement: 128 candidate points on 3 rings from the origin at 32-chunk spacing, with each ring holding one part of the set. The 26.4.1 equivalent is the `strongholds` concentric-rings placement: distance 32, count 128, spread 3 (verify).
- Nether fortress: vanilla nether bridge, placed in the nether region of the age. The 26.4.1 equivalent is the `fortresses` structure in the nether-complexes set: random spread, spacing 27, separation 4, using the salt value from the vanilla data (verify).
For a 26.4.1 coder: add these as structure-set entries in the age's dimension rather than writing a generator; the feature locator returns the nearest structure of the given name.

Skylands (read): a 7-octave noise field is sampled per column (horizontal scale 2 and 1 on the vertical axis, per the call's arguments). For each column the cut height is 76 plus the noise value (truncated to an integer). Every block at or above that height is removed (air), and every water block above layer 0 is removed, so only the cut-out land of the base terrain survives. The noise amplitude is not resolved as a numeric range in this pass (open item). The constant 0.03125 defined in the class is not used by the body (dead constant; do not port it).

Tendrils (read): each chunk runs the cave generator from the chunk: the number of tunnel starts is random(random(random(40) + 1) + 1), kept only with a 1 in 15 roll, else zero. A start is at the chunk's x and z (random 0 to 15 each), and at height random(random(120) + 8) (so most starts are below 64). With a 1 in 4 roll a large node is first carved (its radius starts at 1 to 7) and 1 to 4 more tunnels are added. Each tunnel is a walk of up to (range * 16 - 16) steps (range is the vanilla base value, 8, so up to 112 steps, minus a random part), each step advancing about 1 block along a random heading and pitch, with a radius of 1.5 to about 3.5 (larger with a 1 in 10 roll); each tunnel forks in two at a random step with a 1-in-6 chance of a flat walk. A block is carved when it lies inside the tunnel ellipsoid (vertical radius 0.7 of the horizontal one at the centre). Carving: with a non-air filler, every block in the ellipsoid becomes the filler (block and metadata); with air as filler, only three ground block types are removed. The default filler is the field amq.M with metadata 0 (identity unresolved, open item).

## Open items

- Block identities not resolved in this pass: the terrain fill default (field amq.w), the bedrock block (field amq.C, presumed bedrock by use), the tendril default filler (field amq.M), the obelisk base-exclusion block (field aV), and the three carve-allowed ground types for air-filled tendrils (fields amq.w, amq.y, amq.x). Coder: take the identities from the block table, not from these names.
- Vanilla lake shape, mineshaft, stronghold and nether fortress generators are vanilla code not in the tree: values above are recalled and marked "verify".
- Skylands noise amplitude is not resolved as a numeric range.
- Average ground level and sea level defaults come from the age controller (not read here).
- Lighting: the three controllers are read exactly; the engine's order of scale and table lookup is the engine's and is not changed.
- Rarity for the lighting symbols (0.93, 0.81, 0.75) is from the rarity table.
