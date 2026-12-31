---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:xp-filledbucket-content
- mod:openblocks
- role:content-author
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-shared-content', '@openblocks-filledbucket-tank', '@openblocks-filledbucket-tank-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: filledbucket: data files (content)

Write the data files for the XP bucket (filledbucket, meta xpbucket) under mods/openblocks/content/: item file and item model. No recipe and no loot table: it has no crafting recipe (its only source is a tank). The sprite is named in the For base list, never in this ticket's files.

Size: ~20k tokens.
Covers: filledbucket
Read first: spec filledbucket
Files: mods/openblocks/content/items/filledbucket.json, mods/openblocks/content/models/item/filledbucket.json

## Comments

### 2026-12-30T06:42:31Z · @content-author

[content-author] partial: The XP bucket's item file, model and creative tab entry are written; its picture has not been looked at.
Files: mods/openblocks/content/data/openblocks/horizon/item/filledbucket.json, mods/openblocks/content/assets/openblocks/items/filledbucket.json, mods/openblocks/content/assets/openblocks/models/item/filledbucket.json, mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json
STATUS: partial
TEST: two buckets are two stacks of one: passed. content-gen --check clean.
LEFT: Stopped by the token budget (3.06M billed), not by a finished check. The photo scenario (it looks different from the empty bucket) needs --drawn and was not played. No picture of a tank, its fluid, the tank item or the bucket has been looked at. The drawn run 'zztankpic' was started and its result not read (target/fleet/scratch/zztp.txt, target/e2e-report/part_zztp/photo_zztank_some.png).
SHARED FILES: none.
CORE-NEEDS: none

### 2026-12-30T08:01:36Z · @content-author

[content-author] done: The xp bucket has its item, model and picture, and looks different from the empty bucket.
Files: mods/openblocks/content/data/openblocks/horizon/item/filledbucket.json, mods/openblocks/content/assets/openblocks/items/filledbucket.json, mods/openblocks/content/assets/openblocks/models/item/filledbucket.json
Final build native-050b304-44a6e270342f (run xpO, 10 of 10, a selection); most scenarios ran on native-050b304-4a15cafebbb9 (xpI, xpJ, and xpK to xpN with the corrected loot table). Between those builds only formatting and the handling of one ignored result in tank.rs changed. Contract filledbucket.json: 5 of 5 passed as written (4 in xpJ, the photo scenario in xpE and xpL). I looked at the picture of xpE: a bucket with green and yellow juice, named 'XP Bucket'. LEFT OUT: Nothing. ONLY A PERSON CAN JUDGE: Nothing. SHARED FILES: none. TEST: cargo test --manifest-path mods/openblocks/Cargo.toml: 196 passed. cargo clippy --all-targets -- -D warnings: clean. make hooks-cargo: 18 passed. make check-mods MOD=openblocks: OK.

## Resolution

### 2026-12-30T08:01:36Z · @conductor

The xp bucket has its item, model and picture, and looks different from the empty bucket.
