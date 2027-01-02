# ExtrabiomesXL 3.11.0 (MC 1.4.7): part C2, resolved biome data

Scope: resolves the unresolved references in part C (`extrabiomes.lib`, `module.summa.biome`, `helpers.BiomeHelper`, `proxy.CommonProxy`). Obfuscated names are written as slots (for example "block slot A1" or "forest slot"). Every item carries its evidence. "unverified" marks a guess.

Evidence labels: E1 = the enum default ID list; E2 = the proxy and helper code path; E3 = the biome constructor (which setter, which copied slot); E4 = creature weight matched to a known 1.4.7 list; E5 = known 1.4.7 vanilla value; E6 = value matches part C.

## Corrections to part C

- C-1 (section 1, weight): the proxy `addBiome` has no weight. It appends the biome to each world type's biome list (E2). Part C said the weight is set in the proxy; that is wrong. Weighting in 1.4.7 is therefore not controlled here; treat the overworld weight as the vanilla default (unverified).
- C-2 (section 2, taiga copy): the vanilla taiga slot (`TAIGA` -> taiga) is not what Snowy Forest, Snowy Rainforest and Mountain Taiga read. They read a different taiga-family slot U (E2, E3). Working values 0.25 / 0.8 are kept but are unverified; U is most likely taiga hills (E5 guess), alternative ice plains (0.0 / 0.5).
- C-3 (section 2, Mountain Desert): it copies slot S, not the desert slot (E2, E3). S is not in the vanilla settings map. Most likely desert hills (T 2.0, R 0.0 from desert family; unverified).
- C-4 (section 2, Meadow): temperature and rainfall are not set (E3). The vanilla base default applies, which is 0.5 / 0.5 (E5, unverified in this build). Resolved to T 0.5, R 0.5. Set explicit values in the port.
- C-5 (section 6, Mountain Taiga): T is 0.0 (E3). The modern T is -0.6, not -0.4 as part C had.
- C-6 (section 6, Savanna): R 0.0 (desert copy). Humidity = -1.0, not -0.6 as part C had.
- C-7 (section 6, Mountain Desert and Mountain Ridge): R 0.0, so humidity = -1.0, not -0.3 and -0.6. Both are corrected in section 5 below.
- C-8 (section 3, creatures): the field used for the hostile list is confirmed by the swamp entry (slime), so the second list is hostile (E4). Creature identities are in section 3 below.
- C-9 (section 1, world types): the two base world types are added explicitly, then an event may add more (E2). Their identity (DEFAULT, LARGE_BIOMES) stays unverified.
- C-10 (section 2, flags): the snow setter is the one used on glacier, ice wasteland, alpine, snow forest and snowy rainforest; the no-rain setter is used on mountain desert, mountain ridge and wasteland (E3). Names are vanilla names (set-snow, set-no-rain; unverified in this build). Part C's "unverified" on the flags is now resolved in behaviour: snow flag = snow precipitation, no-rain = no precipitation.
- C-11 (section 2, water): the second colour field on two biomes is the water colour multiplier (E3). Mini Jungle water = 24B01C, Wasteland water = F08000. Every other biome uses the default water colour.
- C-12 (section 1, IDs): the default ID list is confirmed in the enum (E1): 32 to 59, in the same order as part C table 2. The seven vanilla settings have ID 0 and no class.

## 1. Top and filler blocks (resolved)

Only four biomes set a top or filler (E3). All others use the vanilla base (grass top, dirt filler; E5).

| biome | top | filler | evidence |
|---|---|---|---|
| alpine | block slot A1 | block slot A1 | constructor sets both to the same ref. A1 unresolved. Candidates: stone (1) or snow (80). Lean stone (rocky peak), unverified. |
| glacier | block slot A2 | block slot A3 | A2 is the snow-type block, A3 the ice-type block. Candidates snow (80) and ice (79) in that order. Unverified. |
| ice_wasteland | block slot A2 | block slot A2 | both snow-type. Unverified. |
| mountain_desert | sand (12) | sand (12) | the desert slot's blocks are sand (E5); this biome copies the desert family. Unverified. |

Notes: A2 and A3 are the two ice-family refs and are used the same way in glacier and ice wasteland, so they are the snow and ice pair (unverified). Block numbers must be read from the mod's own registry in the port, not from these refs.

## 2. Creatures each biome adds or removes (resolved)

Two lists exist on each biome: a passive list (the field used for animals) and a hostile list (E4: the swamp slime entry is hostile).

Creature identities (E4 weight match, unverified for two of them):
- P1 = wolf. Weights 5 (forest-like) and 8 (taiga-like) match the 1.4.7 wolf entries for forest and taiga. Confidence medium-high.
- P2 = chicken. Weight 10, group 4-4 used in jungle biomes (unverified).
- H1 = ocelot or creeper (unverified). Weight 2, group 1-1, in the hostile list. Ocelots are passive in 1.4.7, so creeper is more likely for a hostile slot. Decide in the port: use creeper unless the spec says otherwise.
- H2 = slime. Weight 1, group 1-1, in the swamp hostile list (E4, medium-high).

Per biome (passive = list add or clear; hostile = list add; base = inherit vanilla):

| biome | passive | hostile |
|---|---|---|
| alpine | P1 w8 g4-4 | base |
| autumn_woods, birch_forest, forested_hills, forested_island, pine_forest, snowy_forest, woodlands, temperate_rainforest, snowy_rainforest (inherits temperate) | P1 w5 g4-4 | base |
| mountain_taiga | P1 w8 g4-4 | base |
| extreme_jungle, mini_jungle | P2 w10 g4-4 | H1 w2 g1-1 |
| green_swamplands | base | H2 w1 g1-1 |
| glacier, ice_wasteland, mountain_desert, mountain_ridge, wasteland | cleared | base |
| green_hills, marsh, meadow, rainforest, redwood_forest, redwood_lush, savanna, shrubland, tundra | base | base |

Hostile lists are never removed here (E4).

## 3. Temperature, rainfall, height and colours of copied biomes (resolved)

Vanilla slot values used (E2, E5; unverified where noted):
- forest slot: T 0.7, R 0.8 (E5, medium).
- jungle slot: T 1.2, R 0.9 (E5, medium).
- swamp slot: T 0.8, R 0.9 (E5, medium).
- desert slot: T 2.0, R 0.0 (E5, high).
- desert-hills slot S: T 2.0, R 0.0 (unverified).
- taiga-family slot U: T 0.25, R 0.8 (unverified; see C-2).
- base default: T 0.5, R 0.5 (E5, unverified).

Each biome's T and R = the slot value plus its offset from the constructor (E3): forested hills T = forest - 0.1; forested island T = forest + 0.1; green hills T = forest - 0.1, R = forest + 0.1; green swamplands T = swamp - 0.1; marsh = swamp.

## 4. Proxy, world types and entry

- addBiome (E2): for each world type in the set, add the biome to that world type's biome list. No weight, no group (C-1).
- World type set: the two explicit base types, then any added by the discover event. Enabled custom biomes (ID not 0) are passed to the proxy, then to the spawn-biome and stronghold-biome managers (E2). So every enabled custom biome allows player spawn and strongholds.
- Villages: allowVillages default true; a biome with ID 0 is forced off.

## 5. Corrected 6-axis climate table

Mapping (part C section 6, unchanged): temperature_modern = clamp((T - 0.75) / 1.25, -1, 1); humidity = clamp(2R - 1, -1, 1). Continentalness C, erosion E, weirdness W, depth D are set by height (tall = low erosion, flat = high erosion) and by the slot's sea level. Each row is a point; interval = point +/- 0.05 on every axis. No two biomes share the same T and H unless their C, E or W differ by at least 0.2.

| biome | T | H | C | E | W | D | separated from |
|---|---|---|---|---|---|---|---|
| alpine | -0.6 | -0.8 | 0.6 | -0.8 | 0.6 | 0 | ice wasteland (E, C) |
| ice_wasteland | -0.6 | -0.8 | 0.2 | 0.6 | -0.5 | 0 | alpine |
| glacier | -0.6 | -1.0 | 0.5 | -0.4 | 0.0 | 0 | tundra (E, W) |
| tundra | -0.6 | -1.0 | 0.2 | 0.8 | -0.9 | 0 | glacier |
| mountain_taiga | -0.6 | 0.6 | 0.4 | -0.2 | 0.7 | 0 | unique T/H |
| snowy_forest | -0.4 | 0.6 | 0.3 | 0.5 | -0.7 | 0 | unique T/H |
| snowy_rainforest | -0.4 | 1.0 | 0.2 | 0.5 | -0.4 | 0 | unique T/H |
| meadow | -0.2 | 0.0 | 0.2 | 0.5 | -0.8 | 0 | unique T/H |
| shrubland | -0.28 | 0.2 | 0.1 | 0.1 | 0.1 | 0 | birch (H, E) |
| birch_forest | -0.28 | 0.4 | 0.0 | 0.4 | -0.2 | 0 | shrubland |
| forested_hills | -0.12 | 0.6 | 0.2 | -0.2 | 0.3 | 0 | unique T/H |
| green_hills | -0.12 | 0.8 | 0.3 | -0.5 | 0.4 | 0 | temperate rainforest (E) |
| temperate_rainforest | -0.12 | 0.8 | 0.2 | 0.5 | 0.2 | 0 | green hills |
| autumn_woods | -0.04 | 0.6 | 0.1 | 0.45 | -0.35 | 0 | woodlands, pine (E, W) |
| woodlands | -0.04 | 0.6 | 0.2 | 0.1 | -0.4 | 0 | autumn (E), pine (W) |
| pine_forest | -0.04 | 0.6 | 0.1 | 0.2 | -0.7 | 0 | woodlands (W) |
| green_swamplands | -0.04 | 0.8 | -0.3 | 0.6 | -0.6 | -0.05 | marsh (T, W) |
| marsh | 0.04 | 0.8 | -0.5 | 0.7 | -0.2 | -0.05 | green swamp |
| forested_island | 0.04 | 0.6 | -0.3 | 0.3 | -0.3 | -0.05 | unique T/H |
| redwood_forest | 0.28 | 1.0 | 0.2 | -0.3 | 0.5 | 0 | rainforest (W, E) |
| rainforest | 0.28 | 1.0 | 0.1 | 0.3 | -0.2 | 0 | redwood forest, lush (W) |
| redwood_lush | 0.28 | 1.0 | 0.2 | 0.3 | -0.7 | 0 | rainforest (W) |
| extreme_jungle | 0.36 | 0.8 | 0.2 | -0.6 | 0.9 | 0 | mini jungle (E, W) |
| mini_jungle | 0.36 | 0.8 | 0.2 | 0.6 | 0.5 | 0 | extreme jungle |
| savanna | 1.0 | -1.0 | 0.0 | 0.2 | 0.2 | 0 | desert, ridge, wasteland (C, E, W) |
| mountain_desert | 1.0 | -1.0 | 0.5 | -0.6 | 0.9 | 0 | wasteland (E), ridge (E, W) |
| mountain_ridge | 1.0 | -1.0 | 0.6 | -0.9 | -0.9 | 0 | desert (E, W) |
| wasteland | 1.0 | -1.0 | 0.5 | 0.8 | 0.9 | 0 | desert (E) |

Corrected from part C: mountain taiga T -0.6 (was -0.4); savanna H -1.0 (was -0.6); mountain desert H -1.0 (was -0.3); mountain ridge H -1.0 (was -0.6). Forest-family separation now uses E and W with 0.2 margins; unverified against the real noise scales.

## 6. Final data table (one row per biome)

Key: T = temperature, R = downfall (rainfall), precip = rain / snow / none (none = no-rain flag). Grass and foliage show the colour-sampling arguments (T, R) used by the code; the hex value needs the vanilla colour maps, which are not in the decompiled source (unverified). "base" = vanilla default. Water default = FFFFFF. Sky default for all (unset). Trees and plants per chunk from part C section 4 and its decoration table. Flowers/grass default 2/1 unless stated.

| id | biome | T | R | precip | grass / foliage sample | map hex | water | top / filler | passive / hostile | trees, flowers, grass, other |
|---|---|---|---|---|---|---|---|---|---|---|
| 32 | alpine | 0.0 | 0.1 | snow | (0.0, 0.1) / base | 8DACC4 | FFFFFF | A1 / A1 | P1 w8 / base | trees 7, flowers 0, grass 0 |
| 33 | autumn_woods | 0.7 | 0.8 | rain | (1.0, 0.1) / (1.0, 0.1) | F29C11 | FFFFFF | base | P1 w5 / base | trees 9, grass 6, mushrooms 3 |
| 34 | birch_forest | 0.4 | 0.7 | rain | (0.4, 0.7) | 62BF6C | FFFFFF | base | P1 w5 / base | trees 7 |
| 35 | extreme_jungle | 1.2 | 0.9 | rain | base | 2C4205 | FFFFFF | base | P2 w10 / H1 w2 | trees 50, flowers 4, grass 25 (grass 75 fern 25) |
| 36 | forested_hills | 0.6 | 0.8 | rain | (0.8, 1.0) / (0.8, 1.0) | base map | FFFFFF | base | P1 w5 / base | trees 7, flowers 1, grass 5 |
| 37 | forested_island | 0.8 | 0.8 | rain | (0.4, 0.7) | 62BF6C | FFFFFF | base | P1 w5 / base | trees 7, grass 3 |
| 38 | glacier | 0.0 | 0.0 | snow | base | 77A696 | FFFFFF | A2 / A3 | cleared / base | none |
| 39 | green_hills | 0.6 | 0.9 | rain | (0.7, 0.8) | 68C474 | FFFFFF | base | base / base | flowers 1 |
| 40 | green_swamplands | 0.7 | 0.9 | rain | base | 68C474 | FFFFFF | base | base / H2 w1 | trees 4, lily 4, flowers 0, mushrooms 8, reeds 10, sand 0/0 |
| 41 | ice_wasteland | 0.0 | 0.1 | snow | base | 7DA0B5 | FFFFFF | A2 / A2 | cleared / base | none |
| 42 | marsh | 0.8 | 0.9 | rain | base | 0000FF | FFFFFF | base | base / base | grass 999 (clamp), reeds 10 |
| 43 | meadow | 0.5 | 0.5 | rain | (1.0, 1.0) | base map | FFFFFF | base | base / base | flowers 9, grass 12 |
| 44 | mini_jungle | 1.2 | 0.9 | rain | base | 41D923 | 24B01C | base | P2 w10 / H1 w2 | trees 15, lily 12, flowers 5, mushrooms 2, reeds 70, clay 3 |
| 45 | mountain_desert | 2.0 | 0.0 | none | base | FA9418 | FFFFFF | sand / sand | cleared / base | dead bush 2, reeds 50, cacti 10 |
| 46 | mountain_ridge | 2.0 | 0.0 | none | base | C4722F | FFFFFF | base | cleared / base | grass 12 |
| 47 | mountain_taiga | 0.0 | 0.8 | rain | base | 0B6659 | FFFFFF | base | P1 w8 / base | trees 10 |
| 48 | pine_forest | 0.7 | 0.8 | rain | (0.4, 0.6) | 469C7E | FFFFFF | base | P1 w5 / base | trees 10 |
| 49 | rainforest | 1.1 | 1.4 | rain | base | 0BD626 | FFFFFF | base | base / base | trees 7, grass 4 (grass 75 fern 25) |
| 50 | redwood_forest | 1.1 | 1.4 | rain | base | 0BD626 | FFFFFF | base | base / base | trees 17 (redwood) |
| 51 | redwood_lush | 1.1 | 1.4 | rain | base | 4AC758 | FFFFFF | base | base / base | trees 17 (redwood 50, fir 50) |
| 52 | savanna | 2.0 | 0.0 | rain | base | BFA243 | FFFFFF | base | base / base | flowers 1, grass 17 |
| 53 | shrubland | 0.4 | 0.6 | rain | base | 51B57D | FFFFFF | base | base / base | shrub 200 / empty 100, flowers 3 |
| 54 | snowy_forest | 0.25 | 0.8 | snow | (0.0, 0.2) | 5BA68D | FFFFFF | base | P1 w5 / base | trees 8, flowers 1, grass 4 |
| 55 | snowy_rainforest | 0.25 | 1.3 | snow | (0.0, 0.1) | 338277 | FFFFFF | base | P1 w5 / base | trees 17, grass 16, mushrooms 2 |
| 56 | temperate_rainforest | 0.6 | 0.9 | rain | base (grass 75 fern 25) | 338235 | FFFFFF | base | P1 w5 / base | trees 17, grass 16, mushrooms 2 |
| 57 | tundra | 0.0 | 0.0 | rain | base | 305A85 | FFFFFF | base | base / base | flowers none, grass none, sand 0/0 |
| 58 | wasteland | 2.0 | 0.0 | none | base | 9E7C41 | F08000 | base | cleared / base | dead bush 3 |
| 59 | woodlands | 0.7 | 0.8 | rain | (1.0, 0.2) | 85B53E | FFFFFF | base | P1 w5 / base | trees 8, grass 3 |

Tundra precipitation is listed as rain (no snow flag); at T 0.0 the 1.4.7 rule makes it snow visually. Check in the port.

## Unclear (unverified)

- A1 (alpine top and filler) and the snow/ice pair A2, A3 (glacier, ice wasteland): block identities. Read the mod's registry before writing the JSON.
- S (mountain desert) and U (snowy forest, snowy rainforest, mountain taiga): which vanilla slot. Values are working guesses.
- H1 (extreme jungle, mini jungle): ocelot or creeper.
- P2 (jungle): chicken.
- Base defaults for T/R (0.5/0.5) and the base grass/dirt, and the overworld weight of the entry.
- Grass and foliage hex values (need the colour maps); the water default and sky default are assumed.
- World type identities for yn.b and yn.d.
- The 6-axis points are hand-set, not checked against real noise scales; the separation claims hold only for the listed pairs.
