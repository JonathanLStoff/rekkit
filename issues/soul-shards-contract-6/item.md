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

19 content-author problems remain (soul_cage and soul_forge: 6 faces each; icons of blank_soul_shard, corrupted_essence, corrupted_fragment, corrupted_ingot, soul_shard, vile_dust, vile_sword). Check whether the original archive is absent from this worktree or the asset map names the wrong one; until then the check cannot compare these textures.

## Comments

### 2026-12-28T17:26:44Z · @conductor

Covered: the texture tickets make asset-map.json (the archive is read from the main checkout); scenarios are played in step 8; Cargo.lock follows version-sync and is committed with the port.
