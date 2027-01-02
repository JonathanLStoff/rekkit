---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:entities-tags
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-spawned', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Spawned mobs: vanilla entity type tags

Add each spawned type to every Minecraft 26.4.1 entity type tag that names its template directly, never with replace. Compare with the vanilla data of 26.4.1: the five files listed are the expected ones; drop one that names no template directly, add one that is missing. A tag that only nests another (undead holds skeletons and zombies) needs no file. The wither skeleton does not burn by day. Done: check-mods is clean and the daylight scenarios of spawned_skeleton and spawned_zombie pass.

Size: ~60k tokens.
Covers: spawned_blaze, spawned_skeleton, spawned_wither_skeleton, spawned_zombie, spawned_zombie_villager
Read first: spec Spawned mobs on Horizon
Files: mods/oxidized_shards/content/data/minecraft/tags/entity_type/skeletons.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/zombies.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/burn_in_daylight.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/fall_damage_immune.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/freeze_hurts_extra_types.json

## Comments

### 2026-12-28T17:36:14Z · @content-author

[content-author] done: Seven vanilla entity type tag files for the five spawned types: the five expected plus immune_to_wither and no_anger_from_wind_charge. spawned_wither_skeleton is left out of burn_in_daylight although vanilla lists it. Scenarios not played.
Files: mods/oxidized_shards/content/data/minecraft/tags/entity_type/skeletons.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/zombies.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/burn_in_daylight.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/fall_damage_immune.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/freeze_hurts_extra_types.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/immune_to_wither.json, mods/oxidized_shards/content/data/minecraft/tags/entity_type/no_anger_from_wind_charge.json
STATUS: done. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 7 entity type tags, none with replace. CHECK: make check-mods MOD=oxidized_shards pass; content-gen wrote 0 files. MISSING: none. SOURCE: all 53 entity type tags in the 26.4.1 server jar, downloaded from Mojang's version manifest (sha1 20079a472e74225dc17f924ae69eb7710b372f58 verified), since the worktree has no vanilla data; the jar was only held in memory. Tags that only nest others (undead, wither_friends, sensitive_to_smite...) have no file. DEVIATION: vanilla's burn_in_daylight names minecraft:wither_skeleton directly, but the ticket says the wither skeleton does not burn by day, so spawned_wither_skeleton is not in it; see the follow_up. NOT PROVEN: the daylight scenarios of spawned_skeleton and spawned_zombie, and every other scenario, were not played (the conductor's step 8). contract-check OWNER=content-author exits 2 with 19 problems, all 'no soulshards-b.png / soulshards-i.png in the archives of asset-map.json' on blocks and items, as the ticket expected; none on the spawned types.

## Resolution

### 2026-12-28T17:36:15Z · @conductor

Seven vanilla entity type tag files for the five spawned types: the five expected plus immune_to_wither and no_anger_from_wind_charge. spawned_wither_skeleton is left out of burn_in_daylight although
