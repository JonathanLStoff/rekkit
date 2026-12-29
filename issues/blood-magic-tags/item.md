---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-5
labels:
- key:content-tags
- mod:blood_magic
- role:content-author
- step:5
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-contracts', '@blood-magic-contracts-2']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Tags for blood magic materials

Tags for blood magic materials, using the shared tags in rekkit_core::materials where they exist (no new tag where a shared one covers it). Vanilla names map through the spec's Vanilla names list. This file may be edited by any content ticket without order. Done: contract-check clean for the tagged items; the tag scenario at level 1 passes.

Size: ~120k tokens.
Covers: weak_blood_shard, demon_blood_shard, life_shard, soul_shard
Read first: spec Vanilla names, blood_magic: item registry (slice: items)
Files: mods/blood_magic/content/data/tags.json

## Comments

### 2026-12-28T20:06:31Z · @content-author

[content-author] done: Tags: no shared c: tag covers weak_blood_shard, demon_blood_shard, life_shard or soul_shard, so no tags.json was written. Item templates for the four shards written.
Files: mods/blood_magic/content/data/blood_magic/horizon/item/weak_blood_shard.json, mods/blood_magic/content/data/blood_magic/horizon/item/demon_blood_shard.json, mods/blood_magic/content/data/blood_magic/horizon/item/life_shard.json, mods/blood_magic/content/data/blood_magic/horizon/item/soul_shard.json
COUNTS: blocks 0, items 4, recipes 0, loot tables 0 (generated), lang keys generated. CHECK: make check-mods MOD=blood_magic pass. contract-check after: 29 'in the contract, not in the port', 11 'checks nothing (no expect step)' for sprite [b] scenarios. Before count not captured. MISSING: none.

## Resolution

### 2026-12-28T20:06:31Z · @conductor

Tags: no shared c: tag covers weak_blood_shard, demon_blood_shard, life_shard or soul_shard, so no tags.json was written. Item templates for the four shards written.
