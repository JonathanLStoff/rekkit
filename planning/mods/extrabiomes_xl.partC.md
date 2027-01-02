# ExtrabiomesXL 3.11.0 (MC 1.4.7): part C, biomes

Scope: the 28 custom biomes (`extrabiomes/module/summa/biome/*`), the decoration and weighted-flora choosers, `biomes/BiomeManagerImpl`, `helpers/BiomeHelper`, `handlers/BiomeHandler`, `lib/BiomeSettings`, `lib/DecorationSettings`, `api/BiomeManager`. Behaviour is written in plain words. Vanilla base-biome references are named only by family (forest, jungle, swamp, desert, taiga) where the original code copies a vanilla climate; the exact vanilla numbers are marked unverified.

Units: T = temperature, R = rainfall (vanilla 0..1 scale, some above 1), D = min height (base), E = max height (variation). Both D and E are the vanilla min/max height fields, where 0.1 is near sea level and about 1.5 is a high mountain.

## 1. How the biomes enter the 1.4.7 overworld

- `BiomeHandler.enableBiomes` loops over all 35 settings. For each custom biome that is enabled and has a non-zero ID, `BiomeHelper.enableBiome` runs. That calls the proxy `addBiome(worldTypes, biome)` (the weight is set in the proxy, not in this slice: unverified), then `BiomeManager.addSpawnBiome` and `addStrongholdBiome`. So every enabled custom biome allows player spawn and strongholds.
- World types: the set starts with two vanilla world types (`yn.b` and `yn.d`, presumably DEFAULT and LARGE_BIOMES: unverified) and any others added by a `DiscoverWorldTypesEvent`.
- Villages: `allowVillages` is true by default. A custom biome with ID 0 is forced to not generate and to not allow villages.
- Default IDs run 32 to 59 (table 2). IDs are read from config key `<name>.id`. A duplicate ID throws at startup.
- Vanilla switch: seven vanilla settings (DESERT, EXTREMEHILLS, FOREST, JUNGLE, PLAINS, SWAMPLAND, TAIGA) have no class and no ID. Config keys `vanilla.<name>.enablegeneration` and `vanilla.<name>.allowvillages` default to true. If generation is off, the proxy `removeBiome` is called. Vanilla is not switched off by default.
- Custom biome config keys: `<name>.enablegeneration` (default true), `<name>.allowvillages` (default true), `<name>.id` (default 32..59, in category `biome`).
- Grass and tree choice: `ExtrabiomeGenBase` asks `BiomeManager` for a weighted generator first. If none is registered, it falls back to the vanilla generator.

## 2. Biome table (vanilla data, from each class constructor)

Default ID is from `BiomeSettings`. "Snow" means the snow flag is set. "No-rain" means the second flag is set. Both flags are the vanilla setters, name unverified. Map colour is the value passed to the vanilla colour setter. Water tint is the extra field on two biomes only. Grass and foliage show the arguments to the vanilla colour formula (see the note after the table), or "default" when the climate sets it.

| # | key | default ID | shown name | T | R | D | E | flags | map colour | grass / foliage | water tint | top / filler |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | alpine | 32 | Alpine | 0.0 | 0.1 | 1.3 | 2.1 | snow | 8DACC4 | default | none | same block (unresolved), both |
| 2 | autumn_woods | 33 | Autumn Woods | forest copy | forest copy | 0.2 | 0.8 | none | F29C11 | (1.0, 0.1) / (1.0, 0.1) | none | default |
| 3 | birch_forest | 34 | Birch Forest | 0.4 | 0.7 | 0.0 | 0.4 | none | 62BF6C | default | none | default |
| 4 | extreme_jungle | 35 | Extreme Jungle | jungle copy | jungle copy | 2.1 | 2.3 | none | 2C4205 | default | none | default |
| 5 | forested_hills | 36 | Forested Hills | forest-0.1 (0.6) | forest copy | 0.2 | 1.8 | none | default map | (0.8, 1.0) / (0.8, 1.0) | none | default |
| 6 | forested_island | 37 | Forested Island | forest+0.1 (0.8) | forest copy | -0.8 | 0.8 | none | 62BF6C | (0.4, 0.7) / (0.4, 0.7) | none | default |
| 7 | glacier | 38 | Glacier | 0.0 | 0.0 | 1.4 | 2.1 | snow | 77A696 | default | none | snow-type / ice-type (unresolved) |
| 8 | green_hills | 39 | Green Hills | forest-0.1 (0.6) | forest+0.1 (0.9) | 0.6 | 1.2 | none | 68C474 | (0.7, 0.8) / (0.7, 0.8) | none | default |
| 9 | green_swamplands | 40 | Green Swamplands | swamp-0.1 (0.7) | swamp copy | -0.2 | 0.1 | none | 68C474 | default | none | default |
| 10 | ice_wasteland | 41 | Ice Wasteland | 0.0 | 0.1 | 0.3 | 0.4 | snow | 7DA0B5 | default | none | snow-type / snow-type (unresolved) |
| 11 | marsh | 42 | Marsh | swamp copy | swamp copy | -0.4 | 0.0 | none | 0000FF | default | none | default |
| 12 | meadow | 43 | Meadow | not set (base default, unverified) | not set | 0.0 | 0.0 | none | default map | (1.0, 1.0) / (1.0, 1.0) | none | default |
| 13 | mini_jungle | 44 | Mini Jungle | jungle copy | jungle copy | 0.2 | 0.6 | none | 41D923 | default | 24B01C | default |
| 14 | mountain_desert | 45 | Mountainous Desert | desert-family copy | desert-family copy | 0.4 | 1.4 | no-rain | FA9418 | default | none | same block (unresolved), both |
| 15 | mountain_ridge | 46 | Mountain Ridge | desert copy | desert copy | 1.7 | 1.7 | no-rain | C4722F | default | none | default |
| 16 | mountain_taiga | 47 | Mountain Taiga | 0.0 | taiga copy | 0.3 | 1.2 | none | 0B6659 | default | none | default |
| 17 | pine_forest | 48 | Pine Forest | forest copy | forest copy | 0.1 | 0.3 | none | 469C7E | (0.4, 0.6) / (0.4, 0.6) | none | default |
| 18 | rainforest | 49 | Rainforest | 1.1 | 1.4 | 0.4 | 1.3 | none | 0BD626 | default | none | default |
| 19 | redwood_forest | 50 | Redwood Forest | 1.1 | 1.4 | 0.9 | 1.5 | none | 0BD626 | default | none | default |
| 20 | redwood_lush | 51 | Lush Redwoods | 1.1 | 1.4 | 0.9 | 1.5 | none | 4AC758 | default | none | default |
| 21 | savanna | 52 | Savanna | desert copy | desert copy | 0.0 | 0.1 | none | BFA243 | default | none | default |
| 22 | shrubland | 53 | Shrubland | 0.4 | 0.6 | 0.1 | 0.3 | none | 51B57D | default | none | default |
| 23 | snowy_forest | 54 | Snow Forest | taiga copy | taiga copy | 0.1 | 0.5 | snow | 5BA68D | (0.0, 0.2) / (0.0, 0.2) | none | default |
| 24 | snowy_rainforest | 55 | Snowy Rainforest | taiga copy | 1.3 | 0.4 | 1.5 | snow | 338277 | (0.0, 0.1) / (0.0, 0.1) | none | default (inherits temperate class) |
| 25 | temperate_rainforest | 56 | Temperate Rainforest | 0.6 | 0.9 | 0.4 | 1.5 | none | 338235 | default | none | default |
| 26 | tundra | 57 | Tundra | 0.0 | 0.0 | 0.0 | 0.2 | none | 305A85 | default | none | default |
| 27 | wasteland | 58 | Wasteland | desert copy | desert copy | 0.0 | 0.0 | no-rain | 9E7C41 | default | F08000 | default |
| 28 | woodlands | 59 | Woodlands | forest copy | forest copy | 0.2 | 0.4 | none | 85B53E | (1.0, 0.2) / (1.0, 0.2) | none | default |

"Copy" means the code copies the climate of a vanilla biome of that family. The copied numbers are not resolved here (the vanilla values are obfuscated refs in this build). Working assumptions for the family values, used only in section 4: forest T 0.7 R 0.8; swamp T 0.8 R 0.9; jungle T 1.2 R 0.9; taiga T 0.25 R 0.8; desert T 2.0 R 0.0. All unverified.

Grass and foliage notes: the colour formula is the vanilla grass/foliage colormap sampled at the two numbers given. For the biomes with "default", the climate T and R are used.

Block IDs for top and filler are vanilla block numbers that the code gives as raw IDs. Snow-type and ice-type are unresolved. Where top equals filler, both are the same block. Block identities need a separate lookup before the port.

## 3. Mobs (spawn lists)

Two lists exist on the base biome. Field "K" holds the passive list and field "J" holds the hostile list (inferred: the green swamp entry is the hostile slime-type entry, and the other entries are passive animals). Each entry is (weight, group min, group max). Animal identities are not resolved; only the classes are named as pk, oy, pc, qo.

- Alpine: K add pk, 8, 4-4.
- Autumn Woods, Birch Forest, Forested Hills, Forested Island, Woodlands, Pine Forest, Snow Forest, Snowy Rainforest, Temperate Rainforest: K add pk, 5, 4-4. (Snowy Rainforest inherits this from the temperate class.)
- Mountain Taiga: K add pk, 8, 4-4.
- Extreme Jungle: K add oy, 10, 4-4; J add pc, 2, 1-1.
- Mini Jungle: K add oy, 10, 4-4; J add pc, 2, 1-1.
- Green Swamplands: J add qo, 1, 1-1.
- Glacier, Ice Wasteland, Mountain Desert, Mountain Ridge, Wasteland: K list cleared (no passive animals). Hostile list keeps the vanilla base.
- Green Hills, Marsh, Meadow, Rainforest, Redwood Forest, Lush Redwoods, Savanna, Shrubland, Tundra: no changes (inherit vanilla lists).
- No biome in this slice removes hostile mobs.

## 4. Trees, grass and decoration per biome

Tree weights are relative within a biome. Grass weights are relative too. Note that most biomes have a single grass entry, so the weight does not matter for them.

Trees (generator names as used in code: OAK, BIG_OAK, BIRCH, FIR, big fir, redwood, acacia, taiga, alternate taiga, swamp, custom swamp, shrub, the autumn set):
- Alpine: fir 100.
- Autumn Woods: four autumn colours (brown, orange, purple, yellow) each small 90 + big 10; oak 90 + big oak 10. Total 500.
- Birch Forest: oak 99, big oak 1, birch 9900.
- Extreme Jungle: big oak 2, shrub 9, tall jungle tree (height 10-29) 3, medium jungle tree (height 4-10) 6.
- Forested Hills, Forested Island, Glacier, Green Hills, Ice Wasteland, Marsh, Meadow, Mountain Desert, Mountain Ridge, Snow Forest, Tundra, Wasteland, Woodlands: oak 90, big oak 10.
- Green Swamplands: swamp tree 20, custom swamp tree 80.
- Mini Jungle: swamp tree 100, oak 1, big oak 99. Total 200.
- Mountain Taiga and Pine Forest: taiga 50, alternate taiga 100.
- Rainforest: birch 2, big oak 49999, oak 149997.
- Redwood Forest: redwood 100.
- Lush Redwoods: redwood 50, fir 50.
- Savanna: acacia 100.
- Shrubland: shrub with random 0-2 extra, weight 200; empty (no tree), weight 100.
- Temperate Rainforest and Snowy Rainforest: big fir 200, fir 100.

Grass (generator: tall grass meta 1 = grass; meta 2 = fern):
- Single grass (weight 100): Alpine, Autumn Woods, Birch Forest, Forested Hills, Forested Island, Glacier, Green Hills, Green Swamplands, Ice Wasteland, Marsh, Meadow, Mountain Desert, Mountain Ridge, Mountain Taiga, Pine Forest, Savanna, Shrubland, Snow Forest, Snowy Rainforest, Tundra, Wasteland, Woodlands.
- Grass 75 + fern 25: Extreme Jungle, Mini Jungle, Rainforest, Redwood Forest, Lush Redwoods, Temperate Rainforest.

Decoration counts per chunk (base defaults: waterlily 0, trees 0, flowers 2, grass 1, dead bush 0, mushrooms 0, reeds 0, cacti 0, sand 1, sand second pass 3, clay 1, big mushroom 0). Only values that differ from the default are listed. Tundra's negative values (-999) mean none.

| biome | lily | trees | flowers | grass | dead bush | mushrooms | reeds | cacti | sand / sand2 | clay | big mush |
|---|---|---|---|---|---|---|---|---|---|---|---|
| alpine | | 7 | 0 | 0 | | | | | | | |
| autumn_woods | | 9 | | 6 | | 3 | | | | | |
| birch_forest | | 7 | | | | | | | | | |
| extreme_jungle | | 50 | 4 | 25 | | | | | | | |
| forested_hills | | 7 | 1 | 5 | | | | | | | |
| forested_island | | 7 | | 3 | | | | | | | |
| glacier | | | | | | | | | | | |
| green_hills | | | 1 | | | | | | | | |
| green_swamplands | 4 | 4 | 0 | | 0 | 8 | 10 | | 0 / 0 | | |
| ice_wasteland | | | | | | | | | | | |
| marsh | | | | 999 | | | 10 | | | | |
| meadow | | | 9 | 12 | | | | | | | |
| mini_jungle | 12 | 15 | 5 | | | 2 | 70 | | | 3 | |
| mountain_desert | | | | | 2 | | 50 | 10 | | | |
| mountain_ridge | | | | 12 | | | | | | | |
| mountain_taiga | | 10 | | | | | | | | | |
| pine_forest | | 10 | | | | | | | | | |
| rainforest | | 7 | | 4 | | | | | | | |
| redwood_forest | | 17 | | | | | | | | | |
| redwood_lush | | 17 | | | | | | | | | |
| savanna | | | 1 | 17 | | | | | | | |
| shrubland | | | 3 | | | | | | | | |
| snowy_forest | | 8 | 1 | 4 | | | | | | | |
| snowy_rainforest | | 17 | | 16 | | 2 | | | | | |
| temperate_rainforest | | 17 | | 16 | | 2 | | | | | |
| tundra | | | -999 | -999 | | | | | 0 / 0 | | |
| wasteland | | | | | 3 | | | | | | |
| woodlands | | 8 | | 3 | | | | | | | |

Note on sand: the second sand value is the gravel-style second pass (named sandTwo in the config).

## 5. Config keys and defaults for decoration

Each decoration key is `decoration.<biome><.key>` where the keys are `.waterlily`, `.trees`, `.flowers`, `.grass`, `.deadBush`, `.mushrooms`, `.reeds`, `.cacti`, `.sand`, `.sandTwo`, `.clay`, `.bigMushrooms`. Only values that differ from the default are written.

Oddity: `DecorationSettings.load` sets the loaded config property value to the in-code value when the code has one. The config value is therefore overwritten on load, so a user edit to a biome's decoration count is lost. Recommendation for the port: keep these numbers in code and drop the config keys, or fix the load to keep user values.

## 6. Climate suggestion for a modern 6-axis layout

Mapping used: temperature_modern = (T - 0.75) / 1.25, clamped to -1..1. humidity = 2R - 1, clamped. continentalness: inland 0.2 to 0.6, coast or lake near 0, sea negative. erosion: low (-1..-0.4) for tall mountains, high (0.4..1) for flat. weirdness: 0 for the base, plus or minus 0.3 to 0.9 to split biomes that share a climate. Depth is 0 (surface) for all except marsh and green swamp, which sit a little below sea level (depth -0.05).

Assumed T and R for copied biomes use the working values above (unverified).

| biome | T | H | C | E | W | note |
|---|---|---|---|---|---|---|
| alpine | -0.6 | -0.8 | 0.6 | -0.8 | 0.6 | high peaks, snow |
| autumn_woods | -0.04 | 0.6 | 0.1 | 0.4 | -0.4 | |
| birch_forest | -0.28 | 0.4 | 0.0 | 0.4 | -0.2 | |
| extreme_jungle | 0.36 | 0.8 | 0.2 | 0.2 | 0.8 | |
| forested_hills | -0.12 | 0.6 | 0.2 | -0.2 | 0.3 | |
| forested_island | 0.04 | 0.6 | -0.3 | 0.3 | -0.3 | |
| glacier | -0.6 | -1.0 | 0.5 | -0.3 | 0.0 | |
| green_hills | -0.12 | 0.8 | 0.3 | -0.5 | 0.4 | |
| green_swamplands | -0.04 | 0.8 | -0.3 | 0.6 | -0.6 | |
| ice_wasteland | -0.6 | -0.8 | 0.2 | 0.6 | -0.5 | |
| marsh | 0.04 | 0.8 | -0.5 | 0.7 | -0.2 | |
| meadow | -0.2 | 0.0 | 0.2 | 0.5 | -0.8 | unique slot |
| mini_jungle | 0.36 | 0.8 | 0.2 | 0.6 | 0.7 | |
| mountain_desert | 1.0 | -0.3 | 0.5 | -0.6 | 0.9 | |
| mountain_ridge | 1.0 | -0.6 | 0.6 | -0.9 | -0.9 | |
| mountain_taiga | -0.4 | 0.6 | 0.4 | -0.2 | 0.7 | |
| pine_forest | -0.04 | 0.6 | 0.1 | 0.2 | -0.7 | |
| rainforest | 0.28 | 1.0 | 0.1 | 0.5 | -0.2 | |
| redwood_forest | 0.28 | 1.0 | 0.2 | -0.3 | 0.5 | |
| redwood_lush | 0.28 | 1.0 | 0.2 | 0.3 | -0.5 | |
| savanna | 1.0 | -0.6 | 0.0 | 0.2 | 0.2 | |
| shrubland | -0.28 | 0.2 | 0.1 | 0.1 | 0.1 | |
| snowy_forest | -0.4 | 0.6 | 0.3 | 0.5 | -0.7 | |
| snowy_rainforest | -0.4 | 1.0 | 0.2 | 0.5 | -0.4 | |
| temperate_rainforest | -0.12 | 0.8 | 0.2 | 0.5 | 0.2 | |
| tundra | -0.6 | -1.0 | 0.2 | 0.8 | -0.9 | |
| wasteland | 1.0 | -1.0 | 0.5 | 0.8 | 0.9 | |
| woodlands | -0.04 | 0.6 | 0.2 | 0.3 | -0.5 | |

These are overlap-checked only inside families: the forest family shares T and H, so the W and E values separate them. Verify against the real noise scales before use.

## 7. Oddities and bugs

- Decoration config overwrite (section 5). Recommend code-only counts.
- Tundra uses -999 for flowers and grass. The decorator treats negatives as zero. Recommend writing zero in the port.
- Marsh grass count is 999. Recommend clamping to a sane maximum.
- Redwood Forest and Rainforest use the same map colour. Harmless; keep as is.
- Forested Hills does not set a map colour. The vanilla default applies. Keep.
- Meadow does not set T or R. The base default applies (unverified value). Set explicit values in the port.
- Mountain Desert, Mountain Ridge and Wasteland set the no-rain flag. Keep.
- Glacier and Ice Wasteland clear the passive list and then keep the base hostile list. Keep.
- `BiomeHelper.settingToBiomeGenBase` calls `get()` on an absent optional for a non-vanilla setting. Only reached for vanilla, so it is safe today.
- `BiomeHandler.enableBiomes` logs `biome.toString()` on an Optional for vanilla. Cosmetic.
- Vanilla enable keys are shared under the `vanilla.` prefix; custom biome keys have no prefix. Keep the same key shape if config compatibility matters.

## 8. Unverified

- Vanilla climate numbers for every copied family (section 2 and 6).
- Block identities for top and filler (section 2).
- Animal identities for pk, oy, pc, qo (section 3).
- Overworld weight set by the proxy `addBiome` (section 1).
- Meaning of the snow and no-rain setters (section 2).
- Second world type (section 1).
