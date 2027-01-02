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

# soul_shards: contract-check cannot find soulshards-b.png and soulshards-i.png in the archives of asset-map.json

11 of the 20 contract problems: the six soul_forge faces and the icons of blank_soul_shard, corrupted_essence, corrupted_fragment, corrupted_ingot and vile_dust. Either the original archive is not in this worktree or asset-map.json does not name it; not looked into.

## Comments

### 2026-12-28T17:21:21Z · @conductor

Covered by the tickets items-textures and blocks-textures; contract-check is run again when they are in.
