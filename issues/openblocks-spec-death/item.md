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

# openblocks: spec part death

Part mode, part `death`: the Java in target/fleet/parts/openblocks/death.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:52:15Z · @spec-writer

[spec-writer] partial: death part outlined: grave block, tile entity, drawing, placement search, stop rules, every-stack table, store files and /ob_inventory; tickets not written
Files: planning/mods/openblocks.parts/death.md, planning/mods/openblocks.parts/death.features.json
STATUS: partial. Only remaining work: tickets not written (planning/mods/openblocks.tickets/death.json). make fleet-tickets MOD=openblocks CHECK=1: my lines clean; the only problems left are 'no ticket covers' for my features and other parts' entries until tickets exist. TICKETS: 0 written (not in scope). HOOKS: living_death, living_drops, server_tick (queue), world_data_files, game_rule_bool, level_game_rule, block_entity, block_entity_tick, block_drops, drop_at, use_item_on_block, level_set_weather, level_spawn_entity, block_state_explosion_resistance, register_commands, run_mod_command. CORE: none named (stacks and inventory helpers as base). OPEN: 2 decisions (O1 store files: restore and spawn should take stacks out of the file; O2 creative grave copies the placer's inventory: keep) plus 4 engine gaps. Original bugs fixed in port (policy 1): requiresGraveInInv with no grave item loses the store-list stacks; a lost callback (weak refs) loses the stacks; a consumed grave block lost when no place is found; restore overwrites the slot's stack; bats uncapped (policy 2). Not checked: lang texts, jar file names, creative break drops, tile-entity-missing bare block, EntityBat/IMob, LivingDeathEvent exact tick order, DelayedActionTickHandler tick, lava and water hardness in BRUTAL, timezone of the store date.

### 2026-12-29T22:58:04Z · @spec-writer

[spec-writer] done: death part: outline brought in line with the conductor's answers (every stack path has one live place; store files are copies; no place or failed placing drops the stacks and the used grave item; no weak references); 10 tickets written (death-grave-contract-a/b, -content, -search, -plan, -entity, -draw, -store, -hook, -command), 1030k tokens; make fleet-tickets CHECK=1 has no death problem.
Files: planning/mods/openblocks.parts/death.md, planning/mods/openblocks.parts/death.features.json, planning/mods/openblocks.tickets/death.json
STATUS: done. TICKETS: 10 tickets, 1030k tokens; keys depended on in other parts: base-scaffold, base-content, base-config, base-game-rule, base-textures (all in base.json). HOOKS: living_death, living_drops, server_tick, world_data_files, world_dir, player_inventory, player_set_inventory_slot, player_inventory_slots, game_rule_bool, level_game_rule, level_game_rule_bool, block_entity, block_entity_tick, block_entity_data, set_placed_by, neighbor_changed, use_without_item, use_item_on_block, block_drops, drop_at, level_set_weather, play_level_sound_at_position, level_spawn_entity, item_spawn, block_state_replaceable, chunk_loaded, player_is_creative, player_is_fake, block_state_explosion_resistance, block_entity_submit (BlockEntityDrawContext text), register_commands, run_mod_command, player_command, console_command. CORE: none named (stacks and inventory helpers from rekkit_core inventory). OPEN: 0 (O1 and O2 decided by the conductor and applied; the four engine gaps are answered by engine features: BlockEntityDrawContext::text, player_set_inventory_slot and player_inventory_slots, Game::native_chat, the item tag minecraft:shovels). Heights: the port's limits are -58 and 313 (the original's 6 and 249 in the text). Owner and another player break the grave the same way (no owner check in the original). Creative break of a grave drops its contents in both modes until read (not checked).

## Resolution

### 2026-12-29T22:58:04Z · @conductor

death part: outline brought in line with the conductor's answers (every stack path has one live place; store files are copies; no place or failed placing drops the stacks and the used grave item; no w
