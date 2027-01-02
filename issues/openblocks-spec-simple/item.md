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

# openblocks: spec part simple

Part mode, part `simple`: the Java in target/fleet/parts/openblocks/simple.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:30:18Z · @spec-writer

[spec-writer] done: Simple group (ladder, ropeladder, path, scaffolding, sponge, heal, spongeonastick): part md, features, 21 tickets (7 builds, 14 test-smith contract tickets), 2 open questions, 1 horizon gap.
Files: planning/mods/openblocks.parts/simple.md, planning/mods/openblocks.parts/simple.features.json, planning/mods/openblocks.tickets/simple.json
STATUS: done. SPEC: planning/mods/openblocks.parts/simple.md. REGISTRY: 6 blocks, 1 item, 2 recipes shaped plus 3 shapeless (ladder, path, sponge) and 1 shaped spongeonastick, ropeladder shaped, scaffolding shaped, 0 GUIs (this part: 6 blocks, 1 item, 7 recipes total counting each Config recipe, 0 GUIs). TICKETS: 21 tickets, 1090k tokens, keys depended on in other parts: base-scaffold (the scaffold ticket of the base part, named by the brief; not present yet, so make fleet-tickets CHECK=1 reports it as unknown; that is the only problem left for simple-* lines). HOOKS: is_ladder, neighbor_changed, tick_block, random_tick, block_entity_tick, use_on, use_item, level_collision_boxes, level_block_event, item_burn_time (all found by hook-find). CORE: none needed (vanilla ids only). OPEN: 3 (config key collision spongeRange/spongeStickRange; vanilla ids of obfuscated fields not checked; path procedural model hook). Check: make fleet-tickets MOD=openblocks CHECK=1 shows no simple-* problem except the base-scaffold key; other coverage messages belong to other parts. Content files (mods/openblocks/content) for these blocks are not in these tickets: the schema did not name a content ticket for this group; the base part or a content-author ticket must cover them.

### 2026-12-29T22:32:47Z · @spec-writer

[spec-writer] done: Simple group second round: sponge fire and tick corrections, heal box and saturation, vanilla names filled, path drawn by baked variants (horizon gap dropped), 8 contract tickets, 7 data tickets, 7 code tickets (22 total, 1290k), For base listed.
Files: planning/mods/openblocks.parts/simple.md, planning/mods/openblocks.parts/simple.features.json, planning/mods/openblocks.tickets/simple.json
STATUS: done. SPEC: planning/mods/openblocks.parts/simple.md (has '## For base'). REGISTRY: 6 blocks, 1 item, 6 recipes (ladder, ropeladder, path, scaffolding, sponge, spongeonastick; heal has none), 0 GUIs. TICKETS: 22 tickets, 1290k tokens: 8 contract tickets (test-smith; contract-a and -b for ladder+path+scaffolding, heal+spongeonastick, ropeladder, sponge), 7 data tickets simple-<name>-content (content-author), 7 code tickets simple-<name>. Keys depended on in other parts: base-scaffold and base-content (named by the rules; check reports them as unknown keys until base's part has them: the only simple-* problems). HOOKS: is_ladder, neighbor_changed, set_placed_by, tick_block, random_tick, state_for_placement, level_collision_boxes, level_block_event, block_entity_tick, block_entity_ticks, use_on, use_item, item_burn_time, living_potion_affected. CORE: none (vanilla ids and openblocks:sponge only). OPEN: 2 (path variant count 16 is a guess to check by look; display names of ropeladder and heal chosen by base). Corrections applied: sponge block event sets fire (field_150480_ab); the scheduled tick is set by placement and by func_149674_a only, the random tick runs func_149674_a too, neighbour updates schedule nothing; heal box starts at the block (y..y+2) and effect 23 is saturation; vanilla names from openblocks.names.md used throughout with recipes on the tags of the names file; path drawing is baked variants, horizon follow-up dropped; spongeStickRange has its own key (decision 5). Check: make fleet-tickets MOD=openblocks CHECK=1 reports no simple-* problem except the unknown base-content key (and base-scaffold if base has not filed it yet); other 'no ticket covers' lines belong to other parts.

### 2026-12-29T22:32:47Z · @conductor

Report filed, status not changed to done: issuectl close openblocks-spec-simple: Error: validation: issue openblocks-spec-simple already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-29T22:30:18Z · @conductor

Simple group (ladder, ropeladder, path, scaffolding, sponge, heal, spongeonastick): part md, features, 21 tickets (7 builds, 14 test-smith contract tickets), 2 open questions, 1 horizon gap.
