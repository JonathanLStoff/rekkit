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

# soul_shards: contract-check finds no soulshards-b.png or soulshards-i.png in the archives of asset-map.json

19 contract problems over soul_cage, soul_forge and all seven items. Cause not established: the original's archive may be missing in this worktree or unmapped. content/assets/soul_shards/textures/item/ does not exist here either, so the item sprites are unchecked.

## Comments

### 2026-12-28T17:21:21Z · @conductor

Covered by the tickets items-textures and blocks-textures; contract-check is run again when they are in.
