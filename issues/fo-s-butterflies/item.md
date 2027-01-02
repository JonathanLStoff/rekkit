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

# forustry spec slice: butterflies

## Description

Part mode on the slice butterflies: files in target/fleet/parts/forestry_slices/butterflies.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:37:51Z · @spec-writer

[spec-writer] done: Butterflies slice outlined: part outline, features (1 block, 4 items, 5 features, 1 entity) and 13 tickets (about 1530k tokens); fleet-tickets CHECK shows no butterfly lines.
Files: planning/mods/forestry.parts/butterflies.md, planning/mods/forestry.parts/butterflies.features.json, planning/mods/forestry.tickets/butterflies.json
Counts: blocks 1 (lepidopterist_chest), items 4 (butterfly_ge, serum_ge, caterpillar_ge, flutterlyzer), features 5 (butterfly_species_table, butterfly_mating_recipe, butterfly_spawner, lepidopteristtracker, flutterlyzer_gui), entities 1 (butterfly, which replaces the map feature butterfly_entity), multiblocks 0, tickets 13 (keys butterflies-*: genome, contract-1, contract-1b, contract-2, contract-2b, entity, breeding, spawner, mating, items, flutterlyzer, content, glue). Keys of other slices depended on: bee_genetics-genome, bee_genetics-breeding (genome, breeding, and the nursery-based breeding), bee_housing-naturalist-chest (its screen should come after butterflies-content, not the reverse; not named in my tickets). Tree leaf interface (IButterflyNursery canNurse/setCaterpillar, getCaterpillarDrop, leaf maturing) and tree sappiness and yield are in tree_blocks/tree_growth; no key known, so the breeding, spawner, items and glue tickets name them only in descriptions. Unread: GuiAlyzer (overview, mutations, classification pages), ItemInventoryAlyzer, ContainerAlyzer, TileLeaves, IndividualLiving (lifespan ageing), PluginLepidopterology (config and registrations), where butterflyLoot and caterpillarLoot are filled, ModelButterfly, RenderButterflyItem (getIrregularWingYaw), CommandButterfly, CommandButterflyKill, ProxyLepidopterology, AlleleButterflyEffectNone. Health is the EntityCreature default (no setMaxHealth in the class). Facing of the chest is not found. Tolerance BOTH_2..BOTH_5 not read. Entity contract and test tickets: butterflies-contract-2 and 2b cover butterfly.

## Resolution

### 2026-12-28T07:37:52Z · @conductor

Butterflies slice outlined: part outline, features (1 block, 4 items, 5 features, 1 entity) and 13 tickets (about 1530k tokens); fleet-tickets CHECK shows no butterfly lines.
