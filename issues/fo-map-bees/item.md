---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: downright-abject-wax
labels:
- mod:forestry
- step:1
closed: 2026-12-28
closed_by: conductor
---

# forestry map: apiculture, lepidopterology

## Description

Map mode for the named modules of Forestry, both versions (1.7.10-4.2.16.64 wins). Writes planning/mods/forestry.parts/map_NAME.md and map_NAME.features.json. NAME=bees

## Comments

### 2026-12-28T07:03:37Z · @spec-writer

[spec-writer] partial: Mapped Forestry apiculture and lepidopterology (new 1.7.10-4.2.16.64 wins, old decompile for old-only). 17 block and 50 item entries, 44 bee species, 58 bee mutations, 34 butterfly and moth species, 63 recipes. Butterfly mutations unread.
Files: planning/mods/forestry.parts/map_bees.md, planning/mods/forestry.parts/map_bees.features.json
{"REGISTRY": "7 blocks, 27 items, 63 recipes (60 bee, 3 lepidopterology), 0 GUI counted here", "registered_vs_outlined": {"blocks": "7 registrations vs 17 block entries (+8 alveary types in features)", "items": "27 registrations vs 50 item entries", "species_bee": "44 registered (NEW) vs 44 outlined; 3 old-only (reddened, darkened, omega) in features", "species_butterfly_moth": "34 registered (31 butterflies, 3 moths) vs 34 outlined", "mutations_bee": "58 registered vs 58 outlined; old createMutations differs (vindictive chance 99, no reddened/darkened/omega)", "mutations_butterfly": "0 outlined; source not read", "recipes": "bee 60 vs 60 (32 shaped, 2 shapeless, 4 carpenter, 15 centrifuge, 1 fermenter, 1 still, 5 squeezer); lepidopterology 3 vs 3"}, "unread": ["Butterfly mutations: parents and chances (ButterflyHelper, ButterflyGenome not read)", "NEW worldgen hive classes (WorldGenHive subclasses) and NEW ComponentVillageBeeHouse", "NEW GuiBeealyzer and ContainerBeealyzer", "HiveDescription DESERT genChance (folded in outline)", "OLD recipes, OLD minecart meta, OLD version number (archive has no version string read)"], "names_not_found": ["Serum and Caterpillar item names (no lang key)", "beeLarvaeGE uses grammar 'Larvae' as its name"], "vanilla_obfuscated_items": "18 vanilla items referenced by obfuscated field name (field_...) need Horizon item ids"}

### 2026-12-28T07:09:10Z · @spec-writer

[spec-writer] done: Forestry apiculture and lepidopterology map: six fixes applied; all six settled.
Files: planning/mods/forestry.parts/map_bees.md, planning/mods/forestry.parts/map_bees.features.json
1 Blocks: 8 alveary parts added as blocks (BlockAlveary meta 0-7), one alveary feature kept; candle lit/unlit and dyed merged into one block 'candle' (4 states); beehive ids now forest, meadows, desert (Modest), jungle (Tropical), end (Ender), snow (Wintry), swamp (Marshy), swarm; names kept from lang. 2 Serum and caterpillar names: ItemButterflyGE.func_77653_i returns butterfly.getDisplayName() for every type, so the name is the species display name with no type word; lang has no serum or caterpillar key. 3 Butterfly mutations: none registered in NEW (no IButterflyMutation implementation, ButterflyHelper.registerMutation 176-184 has no caller found); OLD has no butterflies. 4 Hive generation: HiveDescription complete (DESERT genChance 1.0, meta 3, MODEST); HiveGen/HiveGenGround/HiveGenHelper and HiveDescriptionSwarmer placed; drops from PluginApiculture.registerBeehiveDrops 640-669 (weights 80/8/3/90, ignoble shares 0.7/0.5/0.4); NEW village ComponentVillageBeeHouse exists (internals not read). 5 All field_ names replaced by minecraft:<id> (grep for field_/func_ in md is empty). 6 OLD-only reddened, darkened, omega: species in PluginForestryApiculture 813-833 (product honey comb 100%, specialty combs meta 12/11/13 100%), registered as templates, obtained by MutationEMC (darkened = modest+wintry EMC 139264; reddened = darkened+tropical EMC 466944; omega = darkened+reddened EMC 933888, all chance 100, PluginEE). Open: minecart meta, OLD candle/apiary recipes, ComponentVillageBeeHouse internals, candle meta, omega secret flag lines 831-832.

## Resolution

### 2026-12-28T07:09:10Z · @conductor

Forestry apiculture and lepidopterology map: six fixes applied; all six settled.
