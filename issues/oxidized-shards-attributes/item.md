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
- role:content-author
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: the cage's mobs have no attribute row; the enchanting table tag is refused at preload

Two content faults the game showed.

1. The five files data/oxidized_shards/horizon/entity_type/spawned_*.json have only a template. Without an "attributes" object the engine gives the type no attribute row: it logs "equipment attributes of oxidized_shards:spawned_wither_skeleton ...: movement attribute: UnknownEntity" for every such mob, over 2000 lines a minute. Add "attributes": {} to all five (horizon/docs/modding/src/how-to/content-mods.md, lines 952-966: it only holds values that differ from the template's; we have none, check the spec's mob section).
2. data/minecraft/tags/enchantment/in_enchanting_table.json names oxidized_shards:soul_stealer as a required entry. While the game preloads its data, before a mod's enchantments are known, that gives an ERROR "Couldn't load tag minecraft:in_enchanting_table as it is missing following references", and a tag with a missing required entry is dropped whole. Write the entry as {"id": "oxidized_shards:soul_stealer", "required": false}. Look for the same in the mod's other tags under data/minecraft/tags/enchantment.

Files: mods/oxidized_shards/content/data. Done when: make agent-gate, make check-mods and make contract-check for oxidized_shards pass. The run in the game is the conductor's; that does not make this ticket partial.

## Comments

### 2026-12-28T22:13:37Z · @content-author

[content-author] partial: Both content faults are fixed in the data files; check-mods and contract-check pass, but agent-gate fails on formatting in hooks/src/lib.rs, which is not a content-author file.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_blaze.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_wither_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_zombie.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_zombie_villager.json, mods/oxidized_shards/content/data/minecraft/tags/enchantment/in_enchanting_table.json
STATUS: all content work done; only the gate is open. COUNTS: 0 blocks, items, recipes, loot tables or lang keys changed; 5 entity types and 1 tag changed. CHECK: make check-mods pass; make contract-check OWNER=content-author pass, nothing remains; make content-gen wrote 0 files; make agent-gate FAILS at `hooks_cargo.py oxidized_shards fmt --check`, hooks/src/lib.rs near line 117 (fn install_again), run twice with the same result. It stops there, so any later gate steps have not been seen on the current tree. An earlier gate run in this session passed, before my content edits were on disk; lib.rs and forge.rs have uncommitted changes that are not mine. MISSING: none. The spec's mob sections (3.4, Spawned mobs on Horizon) give no attribute that differs from the template, so attributes is {}. in_enchanting_table.json is the mod's only enchantment tag. Not run in the game: whether the log lines are gone is for the conductor to confirm. The guide was read from the main checkout, as horizon/docs is absent in this worktree.

### 2026-12-28T22:16:54Z · @content-author

[content-author] done: The five spawned_* entity types have "attributes": {} and the enchanting table tag names soul_stealer as an optional entry; agent-gate, check-mods and contract-check pass.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_blaze.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_wither_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_zombie.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_zombie_villager.json, mods/oxidized_shards/content/data/minecraft/tags/enchantment/in_enchanting_table.json
STATUS: done. COUNTS: 0 blocks, items, recipes, loot tables or lang keys changed; 5 entity types and 1 tag changed. CHECK: make check-mods MOD=oxidized_shards pass; make contract-check OWNER=content-author pass, nothing remains; make content-gen wrote 0 files; make agent-gate pass. MISSING: none. The files were written by the earlier agent on this bead; this session read them and re-ran the checks, changing no content. The gate failure in the earlier partial report (formatting in hooks/src/lib.rs) no longer occurs; this agent did not touch that file. in_enchanting_table.json is the only file under data/minecraft/tags/enchantment. Not run in the game: whether the UnknownEntity and missing-reference log lines are gone is for the conductor to confirm.

## Resolution

### 2026-12-28T22:16:54Z · @conductor

The five spawned_* entity types have "attributes": {} and the enchanting table tag names soul_stealer as an optional entry; agent-gate, check-mods and contract-check pass.
