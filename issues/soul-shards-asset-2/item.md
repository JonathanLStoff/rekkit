---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: asset-map.json has no archive with soulshards-b.png and soulshards-i.png

contract-check cannot compare the forge's faces or the five items' icons (blank_soul_shard, corrupted_essence, corrupted_fragment, corrupted_ingot, vile_dust) until the sheets are found; it may be solved by blocks-textures.

## Comments

### 2026-12-28T17:21:20Z · @conductor

Covered by the tickets items-textures and blocks-textures; contract-check is run again when they are in.
