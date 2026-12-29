---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards
labels:
- step:1
- mod:oxidized_shards
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: spec part other

## Description

## Comments

### 2026-12-28T15:23:36Z · @spec-writer

[spec-writer] done: Part other written (Soul Stealer, between_Tiers, names, registration check); 49 tickets ordered, both checks clean.
Files: planning/mods/oxidized_shards.md, planning/mods/oxidized_shards.features.json, planning/mods/oxidized_shards.parts/other.md, planning/mods/oxidized_shards.parts/other.features.json, planning/mods/oxidized_shards.parts/block_entities.md, planning/mods/oxidized_shards.parts/blocks.md, planning/mods/oxidized_shards.tickets/blocks.json, planning/mods/oxidized_shards.tickets/block_entities.json, planning/mods/oxidized_shards.tickets/entities.json, planning/mods/oxidized_shards.tickets/items.json, planning/mods/oxidized_shards.tickets/other.json
STATUS: done
SPEC: planning/mods/oxidized_shards.md
TICKETS: 4 new (other-tests-a, other-tests-b, other-soul-stealer, other-settings; 220k), 49 in all, 4070k. The new ones depend on blocks-scaffold, blocks-wiring, entities-types, items-content-shard-sword.
CHECKS: fleet-tickets CHECK=1 and contract-check OWNER=spec-writer both clean. A script of my own, counting the stub files of scaffold and wiring too, found no unordered pair on one file, no ticket over 8 reads or 6 files, no cycle.
COUNTS (registered, outlined): blocks 3, 3; items 7, 7; entities 3, 5 (special forms are types of their own); block entities 3, 3; furnace/shapeless/shaped recipes 1/1/4, 1/1/4; soul forge recipes 7, 7; enchantments 1, 1; GUIs 1, 1; event handlers 1, 1; renderers 2, 2; textures 3, 3; names 11, 11 (and 5 for entities); config values 23 (22 ids, 1 setting), 1 setting; structures, biomes, ores, natural spawns, spawn eggs, multiblocks, packets, keys, commands, own creative tab, sounds, ore dictionary, fuels, achievements, loot: none (the port has a creative tab, decided in the items part). The other parts missed no registration.
CORRECTION TO THE BRIEF: between_Tiers is read by the shard only (ItemShard line 87, souls from a spawner). TESoulCage refers to no setting, so no cage ticket uses it.
FINAL ORDER, each wave after the ones before:
1: blocks-scaffold; block_entities-tests-{cage,forge,crystal}-{a,b}; entities-tests-{a,b}; items-tests-{materials,shards,souls}-{a,b}; other-tests-{a,b}
2: blocks-wiring, block_entities-forge-logic, block_entities-cage-rules, block_entities-cage-logic, entities-types, items-content-tags, items-shard-logic
3: blocks-content-cage, blocks-content-forge, blocks-content-crystal, entities-loot, entities-tags, entities-cage-mobs, items-content-materials, other-settings
4: blocks-forge-glyphs, block_entities-forge-recipes, block_entities-cage-hooks, items-content-shard-sword
5: block_entities-forge-hooks, block_entities-cage-look, items-recipes, items-textures, items-shard-hooks, other-soul-stealer
6: blocks-textures, block_entities-forge-screen, items-shard-cage, items-collection
7: blocks-cage-drop, block_entities-crystal-look
8: blocks-crystal-item
DECIDED BY ME: (1) entities-types writes the whole en_us.json (new section 'English names'), so the content tickets do not all edit it; the block and material content tickets now come after it, and so after entities-tests. items-content-shard-sword may add the tab's title. (2) items-content-shard-sword comes after the three block content tickets (its tab lists them). block_entities-forge-recipes after items-content-materials. (3) A tenth hooks module, settings; blocks-wiring hands on eight game-wide hooks, living_death, anvil_update and finalize_spawn among them. (4) Test reads: cage drops '2.5 Filling a soul cage' and merges the Java to BlockCage:8-61; forge drops 'Soul forge sides' (its content is in the description) and merges to BlockSoulForge:15-182.
KNOWN LIMITS: a scenario cannot change a config file, so settings is tested at its default and its parsing by unit tests. That Soul Stealer books are not in 1.4.7's villager trades, loot and creative tab is from knowledge of 1.4.7, not from our archives; today's creative tab shows them.
HOOKS: added register_configs, config_loading, config_reloading; section 9 corrected (is_combine_repairable, can_grindstone_repair, anvil_update in; build_creative_mode_tab_contents out; block_animate_tick is the forge's glyphs, not the cage's smoke). hook-show says no mod of ours uses is_combine_repairable, can_grindstone_repair, anvil_update, living_enchantment_level, register_configs, config_loading or config_reloading yet: first use, untried.
CORE: inventory, hooks/util; nothing new.
OPEN: 1 (Q1, no licence for the art: a person decides). Q2, Q3 and Q5 marked settled from the parts; Q4 is followed as proposed (a tag).
TOOLING: fleet-tickets CHECK=1 compares only the files a ticket lists, so stub files named only in a description are not checked. The horizon/ folder of this worktree is empty (hook-show still works), and tickets name horizon/docs/modding/... paths: fill the submodule in the worktree before step 3.
Nothing committed.

## Resolution

### 2026-12-28T15:23:36Z · @conductor

Part other written (Soul Stealer, between_Tiers, names, registration check); 49 tickets ordered, both checks clean.
