---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: open-blocks
labels:
- mod
- mod:openblocks
- path:planning/mods/openblocks
- step:1
- role:spec-writer
closed: 2026-12-29
closed_by: conductor
---

# openblocks: spec part world

Part mode, part `world`: the Java in target/fleet/parts/openblocks/world.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:32:05Z · @spec-writer

[spec-writer] partial: World part outline and features written; tickets file not written; coordinator's new rules (names file, For base, OpenModsLib reads, pointer ownership) not yet applied.
Files: planning/mods/openblocks.parts/world.features.json, planning/mods/openblocks.parts/world.md
Remaining: (1) update world.md: vanilla names from planning/mods/openblocks.names.md (field_150411_aY = iron_bars, field_151046_w = diamond_pickaxe, field_150367_z dispenser, field_150331_J piston, field_150438_bZ hopper, field_150357_h bedrock, field_151576_e rock material), add a '## For base' heading (display names, creative tab, textures/sounds: blockBreaker*, blockPlacer*, itemDropper_down, textures/models/cannon.png, sound openblocks:cannon.activate), drop the gadgets-cursor open question (pointer is base's; cannon answers onPointingStart/onPointingEnd); replace 'not checked' for slot coordinates, dropItemAt, equipWithAndRightClick with OpenModsLib reads (openmods.container.ContainerInventoryProvider, openmods.fakeplayer.OpenModsFakePlayer#dropItemAt and #tryPlaceItem, openmods.block.OpenBlock#func_149749_a). equipWithAndRightClick is not in OpenModsLib (Forge FakePlayer). (2) write planning/mods/openblocks.tickets/world.json: contract tickets world-<name>-contract-a/-b for blockbreaker, block_placer, item_dropper, cannon, entity_item_projectile (files planning/mods/openblocks.contract/<name>.json and openblocks.contract_b/<name>.json); content tickets world-<name>-content (content-author, under mods/openblocks/content/, after base-scaffold, base-content and both contracts) for the four blocks; code tickets world-blockbreaker, world-block_placer, world-item_dropper, world-cannon (after their content ticket and contracts; cannon after world-projectile), world-projectile (exact key; after base-scaffold and its contracts), GUI tickets world-block_placer-gui and world-item_dropper-gui (after the block code ticket), world-cannon-render (after world-cannon). Keep spec+java <= 8 per ticket. Then run make fleet-tickets MOD=openblocks CHECK=1.

### 2026-12-29T22:40:37Z · @spec-writer

[spec-writer] done: World part finished: world.md corrected (vanilla names, For base, neighbor_changed edge, pointer owned by base, OpenModsLib slot and drop reads, cannon speed cap 6.0), world.features.json rewritten, world.json written with 22 tickets (about 1410k tokens). make fleet-tickets CHECK=1 shows no problem in a world line; the only remaining lines are coverage gaps of other parts.
Files: planning/mods/openblocks.parts/world.md, planning/mods/openblocks.parts/world.features.json, planning/mods/openblocks.tickets/world.json
REGISTRY: 3 blocks + 1 block (cannon), 0 items, 4 recipes, 2 GUIs plus the cannon renderer (part world). TICKETS: 22 tickets, about 1410k tokens. Keys depended on in other parts: base-scaffold, base-content, base-pointer (all present in base.json). The projectile ticket key is world-projectile; the cannon and the machines group wait for it. HOOKS: neighbor_changed (block part, server) for the redstone edge of the three machines (the horizon follow-up is dropped); block_entity_tick, block_entity_sync, block_entity_data_received, menu_extra_data, player_open_menu, menu_slot_rules, menu_screen, level_use_item_on_block, player_destroy_block, level_spawn_item_with_motion, level_spawn_entity, entity_set_velocity, level_play_sound, level_send_particles, general_entity_tick, item_expire, item_entity_set_pickup_delay, block_entity_submit. CORE: none of rekkit_core named; the pointer is base's item (MetasGenericUnstackable.pointer). OPEN: 9 open questions in world.md. Corrections applied from the coordinator's table: field_150411_aY is iron_bars (the cannon's f is iron bars, not iron block), field_151046_w diamond_pickaxe, field_150367_z dispenser, field_150331_J piston, field_150438_bZ hopper, field_150357_h bedrock, field_151576_e rock material, field_151586_h water (the old outline had field_151587_i, which is lava). Read from OpenModsLib this round: ContainerInventoryProvider (constructor only), ContainerBase slot helpers (grid at 62,18 step 18; player inventory at 8,85; hotbar at 8,143), OpenModsFakePlayer#dropItemAt and #tryPlaceItem, BreakBlockAction#usePlayer (the breaker's fake player holds a diamond pickaxe), ItemDistribution#removeFromFirstNonEmptySlot (takes the whole stack) and #insertItemInto, InventoryUtils#inventoryIsEmpty. Cannon speed cap: speed = |d| / s with d = (origin - target) + (0, -(0.02 s^2 + 0.002 s), 0); the largest is at the floor s = 20 with the target 128 blocks straight below, (128 - 8.04) / 20, about 6.0; the port clamps speed to 0..6.0 and refuses targets more than 128 blocks from the cannon. Display names of the four blocks are working names (the original's lang file is not read): base confirms them. Nothing was built or tested.

## Resolution

### 2026-12-29T22:40:38Z · @conductor

World part finished: world.md corrected (vanilla names, For base, neighbor_changed edge, pointer owned by base, OpenModsLib slot and drop reads, cannon speed cap 6.0), world.features.json rewritten, w
