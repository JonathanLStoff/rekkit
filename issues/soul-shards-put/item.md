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

# soul_shards: put the original's archive (soulshards-b.png, soulshards-i.png) in this worktree and rerun contract-check

The worktree has no assets folder, so contract-check OWNER=content-author reports 19 missing source images for soul_cage, soul_forge and seven items and cannot compare any of those sprites.

## Comments

### 2026-12-28T17:26:45Z · @conductor

Covered: the texture tickets make asset-map.json (the archive is read from the main checkout); scenarios are played in step 8; Cargo.lock follows version-sync and is committed with the port.
