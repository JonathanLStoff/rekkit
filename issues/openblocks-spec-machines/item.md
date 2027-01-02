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

# openblocks: spec part machines

Part mode, part `machines`: the Java in target/fleet/parts/openblocks/machines.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:42:44Z · @spec-writer

[spec-writer] partial: Machines part outlined for 5 machines (vacuumhopper, xpbottler, autoanvil, autoenchantmenttable, sprinkler): block, block entity, container, GUI, renderer, model, recipe and settings in planning/mods/openblocks.parts/machines.md; features.json lists the 5 blocks. Left: the '## For base' body and the summary sections; tickets not written.
Files: planning/mods/openblocks.parts/machines.md, planning/mods/openblocks.parts/machines.features.json
STATUS partial. SPEC: planning/mods/openblocks.parts/machines.md. REGISTRY: 5 blocks, 0 items, 0 recipes counted here (5 shaped or shapeless recipes in Config), 5 GUIs. TICKETS: not written (this part's tickets are the other agent's job). HOOKS: block_entity_tick, block_entity_client_tick, block_entity_submit, level_entities_in, experience_orbs, entity_inside, fluid_tank_insert/extract/capacity, declare_fluid, block_fluids, container_insert, container_kind_space, item_container_extract, can_place_item, level_bone_meal, fake_player, play_sound/level_level_event, client_particle_added, particle_key, player_is_secondary_use_active, anvil_update (anvil result: a helper that returns the level cost was not found; search for 'anvil result' was not run). CORE: none needed beyond base's shared XP fluid (xp.md). OPEN: 4 (anvil result helper; tool-slot item of the auto anvil and enchant table tabs field_151046_w is a diamond pickaxe per names table while the Java comment says axe; changeLevel clamp to 1..30; the XP level 30/45 and 5 tank sizes are computed from xp.md, not read from the library).

### 2026-12-29T22:46:52Z · @spec-writer

[spec-writer] done: Machines part finished: For base, summary sections and answered open questions in machines.md; 34 tickets (2420k) in machines.json; fleet-tickets CHECK has no problem in machines lines.
Files: planning/mods/openblocks.parts/machines.md, planning/mods/openblocks.tickets/machines.json
SPEC: planning/mods/openblocks.parts/machines.md. REGISTRY: 5 blocks, 0 items, 5 recipes, 5 GUIs (four custom, sprinkler stock), 5 block entities, 4 renderers. TICKETS: 34 tickets, 2420k; depends on other parts' keys: base-scaffold, base-content, world-projectile, xp-juice. HOOKS: block_entity_tick, block_entity_client_tick, block_entity_submit, level_entities_in, experience_orbs, entity_inside, fluid_tank_insert/extract/capacity, declare_fluid, block_fluids, container_insert, container_kind_space, item_container_extract, can_place_item, level_bone_meal, fake_player, play_sound, level_level_event, client_particle_added, particle_key, player_is_secondary_use_active, anvil_update_server, item_resource_enchant_randomly. CORE: SideConfig and SideMode from rekkit_core (crates/rekkit_core/src/lib.rs). OPEN: 3 (start values of side sets and flags; xp.md level points and tank sizes; exact vanilla anvil numbers).

## Resolution

### 2026-12-29T22:46:52Z · @conductor

Machines part finished: For base, summary sections and answered open questions in machines.md; 34 tickets (2420k) in machines.json; fleet-tickets CHECK has no problem in machines lines.
