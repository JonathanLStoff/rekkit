---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:items-content-shard-sword
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-10', '@soul-shards-contracts-13', '@soul-shards-materials', '@soul-shards-scaffold', '@soul-shards-soul-9', '@soul-shards-soul-10', '@soul-shards-soul-11', '@soul-shards-spawned']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul shard and vile sword: item files, creative tab, swords tag

soul_shard: max_damage 1024, damage 0, max stack 1, common, no repairable component. vile_sword: template minecraft:iron_sword, repairable with oxidized_shards:corrupted_ingot, nothing else changed. The tab with the entries and order of 'Creative tab', the shards as {id, components}. swords.json adds the sword, never with replace. The two names are already in en_us.json; add only the tab's title, Oxidized Shards, if it needs a key there. Done: check-mods is clean, the vile sword's scenarios and the creative tab scenario of shard_tiers pass.

Size: ~70k tokens.
Covers: soul_shard, vile_sword, shard_tiers
Read first: spec Soul shard, Vile sword, Creative tab
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/item/soul_shard.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/vile_sword.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/oxidized_shards.json, mods/oxidized_shards/content/data/minecraft/tags/item/swords.json, mods/oxidized_shards/content/assets/oxidized_shards/lang/en_us.json

## Comments

### 2026-12-28T17:18:28Z · @content-author

[content-author] partial: Item files, swords tag and creative tab written as the ticket asks, but check-mods FAILS: pack_mod.py refuses the tab's {id, components} stacks. No scenario was run.
Files: mods/oxidized_shards/content/data/oxidized_shards/horizon/item/soul_shard.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/item/vile_sword.json, mods/oxidized_shards/content/data/oxidized_shards/horizon/creative_tab/oxidized_shards.json, mods/oxidized_shards/content/data/minecraft/tags/item/swords.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/soul_shard.json, mods/oxidized_shards/content/assets/oxidized_shards/models/item/vile_sword.json, mods/oxidized_shards/content/assets/oxidized_shards/items/soul_shard.json, mods/oxidized_shards/content/assets/oxidized_shards/items/vile_sword.json
STATUS: partial. COUNTS: blocks 0, items 2, recipes 0, loot tables 0, lang keys 0 (names and tab title were already in en_us.json). CHECK: make check-mods MOD=oxidized_shards FAIL: 'creative_tab/oxidized_shards.json: items must be a non-empty list of item ids (namespace:path)'. With the tab temporarily in plain ids (one soul_shard) check-mods passed ([OK], 54 content files), so the stacks are the only failure; the ticket's form was then restored and is what is on disk. contract-check OWNER=content-author FAIL, 25 problems: 19 'no soulshards-b.png / soulshards-i.png in the archives of asset-map.json' (soul_shard and vile_sword icons among them) and 6 'the model draws nothing' on soul_crystal; none is fixed here. NOT VERIFIED: vile_sword scenarios and the shard_tiers creative tab scenario (not run); whether Horizon loads {id, components} tab entries (the spec says so, no other mod's tab uses them, engine source not checked); whether it accepts the full shard listed twice. content-gen added max_damage 250 and max_stack_size 1 to vile_sword.json: the iron sword's own numbers. MISSING: none.

### 2026-12-28T17:20:17Z · @conductor

The tab was right: it matches ItemShard:147-156 and the engine's CreativeTabFile. check-mods, content-gen and the harness now read {id, components} entries; check-mods passes. The scenarios are played in step 8 (soul-shards-play).
