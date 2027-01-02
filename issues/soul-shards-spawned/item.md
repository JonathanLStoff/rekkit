---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:entities-types
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-7', '@soul-shards-contracts-8', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Spawned mobs: the five entity types; all English names

One file per type with only its template, as in the table of 'Spawned mobs on Horizon'; no attributes, no spawn egg, no texture. en_us.json is written whole here, with every name of the mod ('English names'): the other content tickets come after this one and do not touch it. Format: horizon/docs/modding/src/how-to/content-mods.md, 'A living type copies a mob'. Done: check-mods is clean for oxidized_shards and each type can be summoned and looks like its template.

Size: ~60k tokens.
Covers: spawned_blaze, spawned_skeleton, spawned_wither_skeleton, spawned_zombie, spawned_zombie_villager
Read first: spec Spawned mobs on Horizon, English names
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_blaze.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_wither_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_zombie.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_zombie_villager.json, mods/oxidized_shards/content/assets/oxidized_shards/lang/en_us.json

## Comments

### 2026-12-28T16:48:52Z · @content-author

[content-author] done: Five spawned entity types (template only) and the whole en_us.json written; check-mods passes. Not tested in game: summoning and looks are unverified.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_blaze.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_wither_skeleton.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_zombie.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/entity_type/spawned_zombie_villager.json, mods/oxidized_shards/content/assets/oxidized_shards/lang/en_us.json
COUNTS: blocks 0, items 0, entity types 5, recipes 0, loot tables 0, lang keys 17 (the 16 of 'English names' plus the existing itemGroup key, kept). CHECK: make check-mods MOD=oxidized_shards pass. make contract-check OWNER=content-author FAILS with 10 'missing' entries, none of them this ticket's: soul_cage, soul_crystal, soul_forge, blank_soul_shard, corrupted_essence, corrupted_fragment, corrupted_ingot, soul_shard, vile_dust, vile_sword; the ticket says the other content tickets come after this one. content-gen wrote 0 files for the five names. NOT VERIFIED: the ticket's 'each type can be summoned and looks like its template' (no game or scenario was run). The format was taken from the spec section, because horizon/docs/modding/src/how-to/content-mods.md does not exist in this worktree. MISSING: the entities' loot tables and vanilla entity type tags, not in this ticket's file list (see follow_ups).

## Resolution

### 2026-12-28T16:48:52Z · @conductor

Five spawned entity types (template only) and the whole en_us.json written; check-mods passes. Not tested in game: summoning and looks are unverified.
