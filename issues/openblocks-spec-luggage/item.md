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

# openblocks: spec part luggage

Part mode, part `luggage`: the Java in target/fleet/parts/openblocks/luggage.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:48:45Z · @spec-writer

[spec-writer] done: Part luggage written: outline, features file (1 item, 1 mob, 7 features) and 10 tickets (1090k tokens). make fleet-tickets CHECK=1 has no problem in luggage lines; the remaining 53 problems are other parts'.
Files: planning/mods/openblocks.parts/luggage.md, planning/mods/openblocks.parts/luggage.features.json, planning/mods/openblocks.tickets/luggage.json, planning/mods/openblocks.features.json (merged outline: removed a stale luggage_drop_protection entry left by an earlier merge of this part; the luggage_drop id is the map's)
STATUS: done. SPEC: planning/mods/openblocks.parts/luggage.md. TICKETS: 10 tickets, 1090k tokens (contract-a, contract-b, content, mob-state 170k, item, screen, mob-interact, ai 150k, hooks, render). Keys depended on in other parts: base-scaffold and base-content (base's tickets, used by luggage-content). HOOKS: entity_part_with_state and its register_goals, mob_add_goal/mob_remove_goal, mob_set_persistence_required, living_incoming_damage, living_set_health, entity_set_invulnerable, entity_struck_by_lightning, entity_interact and entity_interact_specific, player_open_mod_menu and player_back_mod_menu_slots, entity_container_size, entity_is_shift_key_down, level_spawn_entity, use_item, entity_footstep, level_send_particles, entity_pick_result, register_entity_renderers, register_entity_layers, living_model_posed, register_special_model_renderer, item_expire (listen only), living_owner (read only). CORE: none needed by name (not checked whether rekkit_core has an inventory of 27/54 slots; the mob uses the core inventory once it exists). OPEN: 4 open questions in the outline (sit flag func_70903_f(true) may block the vanilla follow task; the vanilla follow task's teleport rule is not in the dump; the sound and particle ids of random.pop, random.chestopen and portal; the item's special look from the tag's size depends on GenericInventory.readFromNBT). Gaps for horizon: item expiry cancel or extend, item join hook, set a tameable's owner. Conductor: the merged outline has the map's entity id luggage (features line ~1201, EntityLuggage) and this part's entity is luggage_mob: one of the two should be renamed so the contract names do not clash with the item luggage. Tooling: the check prints the kind 'entitie' for entities; not fixed here.

## Resolution

### 2026-12-29T22:48:45Z · @conductor

Part luggage written: outline, features file (1 item, 1 mob, 7 features) and 10 tickets (1090k tokens). make fleet-tickets CHECK=1 has no problem in luggage lines; the remaining 53 problems are other
