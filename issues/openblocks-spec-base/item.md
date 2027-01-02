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

# openblocks: spec part base

Part mode, part `base`: the Java in target/fleet/parts/openblocks/base.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:30:15Z · @spec-writer

[spec-writer] done: Part base of openblocks written: materials (generic 10 ported metas, generic_unstackable pointer) with recipes, creative tab, 91-key config table, game rule, radio villager, shared base classes and handlers (each with its owning group), ore dictionary names. 7 tickets, 770k. fleet-tickets CHECK reports only 'no ticket covers' lines for other parts' outline items; none for base.
Files: planning/mods/openblocks.parts/base.md, planning/mods/openblocks.parts/base.features.json, planning/mods/openblocks.tickets/base.json, target/fleet/progress/openblocks-spec-base.md
REGISTRY: n/a (part mode). TICKETS: 7 tickets, 770k tokens (base-scaffold, base-tests-a, base-tests-b, base-materials, base-config, base-shared-a, base-shared-b). KEYS depended on in other parts: base-scaffold (every openblocks ticket), base-materials (gliderwing, beam, crane_engine, crane_magnet, line, map_controller, map_memory, assistant_base, unprepared_stencil, sketching_pencil, pointer), base-config (the values of every group), base-shared-a (OpenBlock base class and GUI dispatch for every block and GUI group). HOOKS: villager trade hook for radio villager (base-shared-a checks it with hook-find). CORE: c: tags for ingots, dusts, nuggets, rods, dyes; vanilla slimeball, paper, string, ender pearl, feather, white wool (ids not checked). OPEN: see follow_ups and open questions below. Corrections to the map outline: MetasGeneric has 10 ported meta recipes (not 13); cursor (ordinal 8) and miracle_magnet (ordinal 4) are not registered. Recipes in Config.register belong to their groups; base lists the mapping. Scaffold ticket lists its 42 group module files only in its description (files capped at 6).

### 2026-12-29T22:32:45Z · @spec-writer

[spec-writer] partial: Round 2 partly done: base.md rewritten to the decisions (eleven material ids, tags, For base, For the other groups). base.features.json and tickets/base.json still hold round 1 content and must be rewritten.
Files: planning/mods/openblocks.parts/base.md, planning/mods/openblocks.parts/base.features.json (old, to rewrite), planning/mods/openblocks.tickets/base.json (old, to rewrite), target/fleet/progress/openblocks-spec-base.md
Budget reached in round 2. Left to do: (1) base.features.json: 11 material ids (gliderwing, beam, crane_engine, crane_magnet, line, map_controller, map_memory, assistant_base, unprepared_stencil, sketching_pencil, pointer) in place of generic and generic_unstackable; features config_table, game_rule_spawn_graves, radio_villager, mob_blacklist, creative_tab, tags_recipe_names; drop block_base, gui_dispatch, entity_event_handler, server_tick_handler, client_tick_handler, key_bindings, config_recipes_base. (2) tickets/base.json: base-scaffold (scaffolder, step 2); base-tests-a-1..4 and base-tests-b-1..4 (test-smith, step 2; names in groups of up to 3: [gliderwing, beam, crane_engine], [crane_magnet, line, map_controller], [map_memory, assistant_base, unprepared_stencil], [sketching_pencil, pointer]; contract and contract_b); base-content (content-author, step 3, after base-scaffold; en_us, tab order, tag files); base-materials-content-1..4 (content-author, step 3, after base-scaffold, base-content and the matching contract pairs; 22 files need four tickets of six files, not two); base-pointer (domain-builder, step 3, after base-materials-content-4 and its contract pair); base-config (after base-scaffold; the Config.register call-site ticket is gone); base-blacklist, base-radio-villager (after base-config), base-game-rule (hook-engineer, step 3, after base-scaffold); base-textures (asset-smith, step 5, after base-content). (3) rerun make fleet-tickets MOD=openblocks CHECK=1 and check the base lines. (4) base-shared-a and base-shared-b from round 1 are replaced by the three split tickets.

### 2026-12-29T22:37:34Z · @spec-writer

[spec-writer] done: Part base of openblocks rewritten to the decisions: 11 material ids, 5 features, 20 tickets (about 1730k); make fleet-tickets CHECK has no base line; only stale map-level entries generic and generic_unstackable remain flagged.
Files: planning/mods/openblocks.parts/base.features.json, planning/mods/openblocks.tickets/base.json, planning/mods/openblocks.parts/base.md, target/fleet/progress/openblocks-spec-base.md
TICKETS: 20 tickets, about 1730k tokens. Keys: base-scaffold; base-contracts-1..4-a and -b (test-smith, step 2); base-content; base-materials-content-1..4; base-pointer; base-config; base-game-rule; base-blacklist; base-radio-villager; base-textures (step 5). Shared files: src/base/mod.rs is shared by base-config and base-pointer (pointer ordered after config); hooks/src/base/mod.rs is shared by base-game-rule, base-blacklist, base-radio-villager (chained in that order). Material data files use the glob mods/openblocks/content/**/<name>.json (three files per name). Config: 87 keys (91 rows less the 4 crane turtle rows left out); the spec line about 91 keys is corrected. Features: creative_tab, config_table, game_rule_spawn_graves, radio_villager, mob_blacklist, plus the 11 material ids; tags_recipe_names was in the round-2 note but is not in the brief's list, so it is left out (tags are base-content's files). KEYS depended on in other parts: base-scaffold (every openblocks ticket), base-content (every data ticket), base-materials-content-1..4 and their contract pairs (the eleven materials used by other groups' recipes: gliderwing, beam, crane_engine, crane_magnet, line, map_controller, map_memory, assistant_base, unprepared_stencil, sketching_pencil, pointer), base-config (every group's values). HOOKS: villager trade hook needed for base-radio-villager (check with make hook-find). CORE: c: tags and vanilla items; the config reader's online-modifiable marks not checked in rekkit_core. OPEN: profession id 6156 has no engine id (base.md Radio villager); the location of the IPointable trait (world group) is unknown; base-content gathers the For base headings of the parts present when it runs, so it should run after the other parts' tickets are merged.

## Resolution

### 2026-12-29T22:30:16Z · @conductor

Part base of openblocks written: materials (generic 10 ported metas, generic_unstackable pointer) with recipes, creative tab, 91-key config table, game rule, radio villager, shared base classes and ha

### 2026-12-29T22:37:34Z · @conductor

Part base of openblocks rewritten to the decisions: 11 material ids, 5 features, 20 tickets (about 1730k); make fleet-tickets CHECK has no base line; only stale map-level entries generic and generic_u

## Reopen Notes — 2026-12-29

_Add rationale for reopening here._
