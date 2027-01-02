---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-8
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:hook-engineer
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: declare the attributes of the cage's five mob types in code

In the game every armoured or tool-holding spawned_zombie and spawned_wither_skeleton still logs, twice a tick: "equipment attributes of oxidized_shards:spawned_zombie 2410: movement attribute: UnknownEntity". The empty "attributes" object in the content files (oxidized-shards-attributes) did not help: a living type that only a content file defines has no row in the live attribute map. Horizon's doc on EntityAttributesRegistrar (crates/horizon-mod-vocab/src/parts/entity_attributes.rs, lines 45-75) says to declare it.

Do: in mods/oxidized_shards/hooks/src/spawned_mobs.rs register(), call r.declare_entity_attributes("<path>", "minecraft:<template>", vec![]) for the five types and log a refusal, as the other modules do. The registration test in lib.rs then covers it. If an empty list is refused, name one attribute with the template's own value.

Files: mods/oxidized_shards/hooks/src/spawned_mobs.rs. Done when: make hooks-cargo MOD=oxidized_shards CMD=test, make agent-gate and make check-mods pass. The run in the game is the conductor's; that does not make this ticket partial.

## Comments

### 2026-12-29T00:39:24Z · @hook-engineer

[hook-engineer] done: The cage's five mob types declare their attributes in code, each with its template's own values; not yet run in the game.
Files: mods/oxidized_shards/hooks/src/spawned_mobs.rs
HOOKS: spawned_mobs::register -> r.declare_entity_attributes(path, template, vec![]) for spawned_blaze, spawned_skeleton, spawned_wither_skeleton, spawned_zombie and spawned_zombie_villager, with the templates their content files name; a refusal is logged. An empty list is accepted at registration. GAPS: none. CHECK: make hooks-cargo CMD=test pass (60 tests), make check-mods pass, make agent-gate pass. The registration test covers the declarations: with one type temporarily declared twice it failed with 'Duplicate'; that change is reverted and the tests pass again. NOT COVERED by any test here: the template is resolved at resource load, and whether the 'movement attribute: UnknownEntity' log line is gone. Both need the conductor's run in the game: spawn an armoured or tool-holding spawned_zombie and spawned_wither_skeleton and look for that line.

## Resolution

### 2026-12-29T00:39:24Z · @conductor

The cage's five mob types declare their attributes in code, each with its template's own values; not yet run in the game.
