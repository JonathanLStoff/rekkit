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

# openblocks: spec part egg

Part mode, part `egg`: the Java in target/fleet/parts/openblocks/egg.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T23:02:54Z · @spec-writer

[spec-writer] done: Egg part written: goldenegg (block, stage machine, lift and return rules, drawing) and mini_me (entity, AI, owner and skin); 11 tickets (~1210k). Only dangling reference: crane-carried-block, which crane has not written yet.
Files: planning/mods/openblocks.parts/egg.md, planning/mods/openblocks.parts/egg.features.json, planning/mods/openblocks.tickets/egg.json
STATUS: done. SPEC: planning/mods/openblocks.parts/egg.md. REGISTRY (part): 1 block (goldenegg), 0 items (block item only), 1 entity (mini_me), 0 recipes beyond goldenegg's own (1 shaped), 0 GUIs. TICKETS: 11 tickets, about 1210k tokens; keys depended on in other parts: crane-carried-block (EntityBlock; the lift ticket egg-goldenegg-lift is ordered after it), and base-scaffold, base-content (from base). Also expected from crane: MagnetWhitelists.testBlock (the egg asks it; ticket key unknown, assumed inside crane-carried-block). make fleet-tickets MOD=openblocks CHECK=1: the only line of egg that fails is 'egg-goldenegg-lift is after crane-carried-block, which no ticket has as its key' (clears when crane's part is written). Other failures listed are other parts' items and features not yet covered. HOOKS: block_entity_tick, block_entity_on_load, on_chunk_unloaded, server_stopping, fake_player, break_block (cancel), entity_set_no_gravity, entity_set_velocity, explosion (level.explode, no fire), entity_join_level, mob_add_goal, mob_move_to, mob_move_to_path, mob_stop, mob_set_navigation_ticks, mob_set_baby, living_set_attribute_base, entity_mount, entity_start_riding, entity_dismount_location, player_profile, resolve_name, client_player_skins, player_name_entity, add_payload, block_entity_submit (BlockEntityDrawContext), set_placed_by. CORE: none used beyond base's stacks; no rekkit_core items needed. OPEN: 9 open questions (in egg.md, section Open questions). Decisions for the conductor: (1) keep the original's tickCounter not saved (a reload ends a float at once) or save it; (2) MagnetWhitelists accepts the egg's own cell or not; (3) the build height the rise stops at (engine value, not read). Bugs fixed by the port under classic-bug policy rule 1: lifted blocks left floating after unload or server stop (set to fall, list saved as CarriedBlocks); owner profile lookup and skin textures resolved off the tick (the original calls the session service on the server tick); rise capped at build height (rule 2). Not checked: display names (lang file not read), the fallback UUID's skin, names not in the names table (func_110163_bv, func_75491_a, func_75495_e), the online flag of egg/pickBlocks.

## Resolution

### 2026-12-29T23:02:54Z · @conductor

Egg part written: goldenegg (block, stage machine, lift and return rules, drawing) and mini_me (entity, AI, owner and skin); 11 tickets (~1210k). Only dangling reference: crane-carried-block, which cr
