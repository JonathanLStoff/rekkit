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

# forestry spec slice: tree_growth

## Description

Part mode on the slice tree_growth: files in target/fleet/parts/forestry_slices/tree_growth.txt, brief in target/fleet/prompts/forestry-slice.md

## Comments

### 2026-12-28T07:28:11Z · @spec-writer

[spec-writer] partial: tree_growth part written: genome, offspring, saplings, growth, fruit, leaves, treekeeping, species, mutation, treealyzer, items. Girth value table and several bodies not read.
Files: planning/mods/forestry.parts/tree_growth.md, planning/mods/forestry.parts/tree_growth.features.json, planning/mods/forestry.tickets/tree_growth.json
Counts: 0 blocks, 12 items, 8 features, 0 entities, 0 multiblocks; 19 tickets (10 test-smith contract tickets, 9 build tickets), about 1400k effort. Keys of other slices depended on: tree_shapes-base (growth, leaves, shapes), bee_genetics-genome, bee_genetics-mutation, bee_genetics-breeding. Keys others depend on: tree_growth-tree-genome, tree_growth-tree-species. make fleet-tickets CHECK=1 reports only 'tree_shapes-base' missing as a key (other slice, not yet written). Unread: Girth allele value table (not found in the files read; EnumAllele has no girth enum), FruitProviderNone bodies and its default ripening period, FruitProviderPod and TileFruitPod (tree_shapes), Tree.getProduceList/produceStacks, TileLeaves.isDestroyed and setTree tail, TreeGenome getters, GuiTreealyzer page 2, Config research mutation values, ItemRegistryArboriculture ctor args (durability from map_trees), AlleleTreeSpecies bodies, sapling item lang name. Fruit metas not read, so fruit items carry 'meta not read'. Coconut and jujube fruit alleles are declared but not registered in NEW.
