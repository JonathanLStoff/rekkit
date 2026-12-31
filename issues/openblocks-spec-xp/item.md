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

# openblocks: spec part xp

Part mode, part `xp`: the Java in target/fleet/parts/openblocks/xp.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:33:22Z · @spec-writer

[spec-writer] partial: xp part outline and features written; tickets file not written (token budget reached).
Files: planning/mods/openblocks.parts/xp.md, planning/mods/openblocks.parts/xp.features.json
REGISTRY: 3 blocks, 1 item (filledbucket) + tank_item, 1 entity, 2 features. TICKETS: 0 written. HOOKS: declare_fluid, declare_block_entity_type, fill_bucket/bucket_empty, fluid_tank_insert/extract, xp_orb_targeting, summon, set_experience_orb, block_entity_tick, light_emission, analog_output (all present). CORE: rekkit_core fluid::FluidTank and FluidStack used. OPEN: 2 (shower fillFromSide floor; fluid has no contract ticket). Left: write planning/mods/openblocks.tickets/xp.json (19 tickets as planned in progress file), check mods/example_mod/content layout, run make fleet-tickets MOD=openblocks CHECK=1.

### 2026-12-29T22:37:38Z · @spec-writer

[spec-writer] done: xp tickets written: 20 tickets (8 contract, 4 content, 8 code), about 1250k tokens; make fleet-tickets CHECK=1 has no xp problem except the base keys base-content (not written yet).
Files: planning/mods/openblocks.tickets/xp.json
REGISTRY n/a (ticket part). TICKETS: 20 tickets, 1250k. Keys depended on in other parts: base-scaffold, base-content (base). Other parts: none. HOOKS: declare_fluid, fluid_bucket, bucket_fluid, fluid_tank_insert/extract, fill_bucket/bucket_empty, block_entity_submit, fluid_box, light_emission, block_drops, summon, set_experience_orb, xp_orb_targeting, analog_output (tickets name them). CORE: fluid::FluidTank and FluidStack. OPEN: 2 (shower fillFromSide floor of 50: kept per the outline; fluid has no contract ticket). Tickets: xp-juice covers both xpjuice and xp_juice: the merged openblocks.features.json holds xp_juice (map pass, original xpjuice, line ~1147) and xpjuice (part, line ~1648): a duplicate for the conductor to merge. tank_item files sit in xp-tank-content (7 files split to 6 + tank_item tickets share; loot table dropped: block_drops hook gives the one item). xp-tank-content description states that.

## Resolution

### 2026-12-29T22:37:38Z · @conductor

xp tickets written: 20 tickets (8 contract, 4 content, 8 code), about 1250k tokens; make fleet-tickets CHECK=1 has no xp problem except the base keys base-content (not written yet).
