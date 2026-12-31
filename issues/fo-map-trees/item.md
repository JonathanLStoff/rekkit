---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
---

# forustry map: arboriculture, farming, cultivation

## Description

Map mode for the named modules of Forustry, both versions (1.7.10-4.2.16.64 wins). Writes planning/mods/forestry.parts/map_NAME.md and map_NAME.features.json. NAME=trees

## Comments

### 2026-12-28T07:04:20Z · @spec-writer

[spec-writer] partial: Forustry map_trees part (arboriculture, farming, old planters and harvesters) written: 35 species, 35 NEW mutations (22 OLD), 29 wood types, 317 block and 12 item entries, 29 features. Gaps listed in follow_ups.
Files: planning/mods/forestry.parts/map_trees.md, planning/mods/forestry.parts/map_trees.features.json
REGISTRY counts (registered vs outlined): blocks NEW 18 field registrations (12 wood-typed + 6 other) expanding to 301 outlined entries (290 wood-typed, slabsDouble not separate) plus 16 OLD 1.4.7 planter/harvester entries = 317 in JSON; items NEW 5 arboriculture + 7 ItemFruit metas = 12 registered, 12 outlined; wood types NEW 29/29, OLD 16/16 (all OLD woods in NEW); species NEW 35/35 (OLD species definitions not read, so OLD-only species unknown); mutations NEW 35/35, OLD 22/22 (all OLD results exist in NEW; 5 OLD chance/parent differences recorded in the table, NEW wins); recipes NEW arboriculture 303 registered calls, NEW farming 70, OLD arboriculture 70 (grouped in the md, not each one-by-one); OLD farming recipes unread. Names: NEW decompile has no lang folder; names come from the 1.4.7 lang (forustry/core, arboriculture, farming en_US). Wood names for 13 woods without a lang key are the enum names title-cased; fence and log/plank words are lang words of the 1.4.7 lang (tile.for.log1, tile.for.planks, tile.for.stairs); 'not found' where no key exists. Fireproof wood names are constructed, not from lang. Harvester names are matched to classes by crop type, getName() not read. Planter soil block fields amq.* are not named in the decompile. Unread: TreeHelper, Tree, TreeGenome, TreeBranchDefinition bodies; WorldGen subclasses; TileLeaves, TileFruitPod, TileFarmPlain bodies; FarmLogicCereal/Cocoa-less crop seed lists (Ender, Cereal, Peat harvest); OLD Allele species constants; OLD planter and harvester bodies beyond constructors; OLD farm logic bodies except Poale fertilizer/water; OLD PluginForustryFarming registerItems and recipes; OLD Cultivation registerRecipes. Shared: fruit items are ItemFruit in core (ItemRegistryCore), mulch and sturdy casing come from core. Not run: make fleet-tickets, make spec-merge, issuectl, git.

### 2026-12-28T07:10:47Z · @spec-writer

[spec-writer] partial: Forustry map_trees part corrected: JSON names from lang, 1.4.7 species and farm logics, recipes and mutations merged; amq/up 1.4.7 obfuscated names and farmEnder source remain open.
Files: planning/mods/forestry.parts/map_trees.md, planning/mods/forestry.parts/map_trees.features.json
1 English names: settled for all 317 block and 12 item entries (wood names from grammar keys, fireproof '%s (Fireproof)'; not found where lang has no key: sapling item, farm_band). 2 Blocks: settled; JSON already had all 18 NEW registrations (290 wood, sapling_ge, leaves, fruit_pod, arboriculture_chest, mushroom, 6 farm types); farm brick textures are NBT on one farm block, 11 textures. 3 Vanilla name clashes: ACACIA and CHERRY are Forustry's own woods with own bark/planks textures; 20 entries carry not_vanilla; mushroom not_vanilla reworded. 4 Farm logics: Ender (end_stone, fert 20, water 0, harvest at y+1), Cereal (dirt/farmland, wheat_seeds to wheat, 5 and 20 x hydration), Peat (bog earth, harvests PEAT soil, fert 2, water 20 x hydration), 1.4.7 Crops/Watered/Vegetable (Watered fert 10 water 20 x hydration; Vegetable potato+carrot) settled except: Ender germling list (farmEnder) not registered in PluginFarming.preInit, source not found; 1.4.7 Crops ground/resource are 1.4.7 obfuscated amq.aD/amq.y, unmapped. 5 Recipes: 1.4.7 farm recipes (PluginForustryFarming.registerRecipes 299-353) written; 1.4.7 species missing from NEW: Palm and Boojum (both added as features, version 1.4.7). 6 field_ names: none left in the md; csv names used are vanilla ids; the 1.4.7 obfuscated amq.*/up.* names are unmapped (no 1.4.7 mapping in target/fleet/mcp). 7 Headings: each pair merged into one (Tree species, Tree mutations, Old planters and harvesters, Tree and farm recipes). Not read this pass: NEW FarmLogicCrops/other logic bodies besides Watered/Cereal/Peat/Ender; OLD EnumFarmBlock count; Tree, TreeGenome, TileLeaves, TileFruitPod, WorldGen bodies (carried from earlier pass). Validation: JSON valid, 0 duplicate ids (features.json 31 features, 317 blocks, 12 items). Not run: make fleet-inbox, make fleet-tickets, make spec-merge, issuectl, git.
