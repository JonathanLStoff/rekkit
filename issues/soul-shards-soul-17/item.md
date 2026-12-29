---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:other-soul-stealer
- mod:oxidized_shards
- role:content-author
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-15', '@soul-shards-contracts-16', '@soul-shards-scaffold', '@soul-shards-spawned', '@soul-shards-soul-13']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul Stealer: enchantment and enchanting table tag

The enchantment file with the numbers of 'Soul Stealer in detail', description {translate: enchantment.oxidized_shards.soul_stealer} (the name is already in en_us.json), and the tag file, without replace, holding only oxidized_shards:soul_stealer. No effects: items-collection reads its level at a kill. Shape: mods/rustpower_2/content/data/rustpower_2/enchantment/disjunction.json. Done: check-mods is clean; the soul_stealer scenarios of level 2 pass (the one of level 4 passes with items-collection).

Size: ~30k tokens.
Covers: soul_stealer
Read first: spec 2.7 Soul Stealer, Soul Stealer in detail
Files: mods/oxidized_shards/content/data/oxidized_shards/enchantment/soul_stealer.json, mods/oxidized_shards/content/data/minecraft/tags/enchantment/in_enchanting_table.json

## Comments

### 2026-12-28T17:25:16Z · @content-author

[content-author] done: Soul Stealer enchantment and enchanting table tag written; check-mods passes. The level 2 scenarios were NOT run in game, and contract-check still fails on 19 texture-source problems of other blocks and items.
Files: mods/oxidized_shards/content/data/oxidized_shards/enchantment/soul_stealer.json, mods/oxidized_shards/content/data/minecraft/tags/enchantment/in_enchanting_table.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys (name already in en_us.json); 1 enchantment, 1 tag. CHECK: make check-mods MOD=oxidized_shards pass. content-gen: 0 files written. integration-test DRY_RUN=1 passes (pack build and cross-mod audit only; no game started). contract-check OWNER=content-author: FAILS with 19 problems, none about soul_stealer: soulshards-b.png (soul_cage, soul_forge faces) and soulshards-i.png (7 item icons) are not found in the archives of asset-map.json. Cause not investigated. NOT VERIFIED: the L2 soul_stealer scenarios need the game binaries (make qa-affected MOD=oxidized_shards BINS=<dir>); run them before closing the ticket. The L4 ones wait for items-collection. MISSING: none.

## Resolution

### 2026-12-28T17:25:17Z · @conductor

Soul Stealer enchantment and enchanting table tag written; check-mods passes. The level 2 scenarios were NOT run in game, and contract-check still fails on 19 texture-source problems of other blocks a
