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

# openblocks: spec part guide

Part mode, part `guide`: the Java in target/fleet/parts/openblocks/guide.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:53:02Z · @spec-writer

[spec-writer] partial: guide part: Java read and findings written to target/fleet/progress/openblocks-spec-guide.md; guide.md and guide.features.json NOT written (token budget reached); tickets not written
Files: target/fleet/progress/openblocks-spec-guide.md
Next agent: write planning/mods/openblocks.parts/guide.md (with ## For base) and guide.features.json from the progress file; read Config.java guide recipes (around lines 376-410, builderGuide line 392) and the rest listed under NOT YET READ.

### 2026-12-29T23:00:49Z · @spec-writer

[spec-writer] done: guide part written: outline (guide.md with ## For base and hooks table), features (2 blocks, 10 features, no items or entities), 13 tickets (2 contract tickets for guide and builder_guide, 2 data tickets, 9 code tickets incl. the two shape generator tickets). make fleet-tickets CHECK reports no problem in a guide line.
Files: planning/mods/openblocks.parts/guide.md, planning/mods/openblocks.parts/guide.features.json, planning/mods/openblocks.tickets/guide.json
REGISTRY: 2 blocks (guide, builder_guide), 0 items (both use ItemGuide as block item), 0 entities, 0 multiblocks, 10 features. TICKETS: 13 tickets, 970k tokens aimed, keys depended on in other parts: none (base-scaffold and base-content are used by the data tickets; the scaffold must declare the src/guide and hooks/src/guide modules). HOOKS: quads (alpha-blended world quads), block_entity_submit, block_entity_client_tick, block_animate_tick, block_entity_view_distance, use_without_item, use_item_on_block, state_for_placement, neighbor_changed, level_use_item_on_block, player_is_creative, tooltip, custom_data/set_custom_data, block_highlight. CORE: none needed (uses the shared colour table and OpenBlock defaults). OPEN: 11 open questions in guide.md (turn direction table of the rotation buttons not transcribed; item stack size not checked; builder trigger timing and orbit axis mapping not checked; additive blend missing from the engine; creative loaded-chunk check; power read; colour random pick; creative replacement kept; button highlight; item icon; block model rotation). Settings: new guide.maxHalfAxis (64, 1 to 128) for base's Config. Decisions applied from the conductor: cap, setSize per own axis, guideRedstone 0 kept with comment, recipes grg/gtg/grg and grg/ete/grg, one drawing path, shape made once per change.

## Resolution

### 2026-12-29T23:00:49Z · @conductor

guide part written: outline (guide.md with ## For base and hooks table), features (2 blocks, 10 features, no items or entities), 13 tickets (2 contract tickets for guide and builder_guide, 2 data tick
