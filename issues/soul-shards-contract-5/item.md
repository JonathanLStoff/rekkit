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

# soul_shards: contract-check cannot find the original's sprite sheets in this worktree

make contract-check MOD=soul_shards OWNER=content-author reports 19 problems, all 'no soulshards-b.png' or 'no soulshards-i.png in the archives of asset-map.json'. The worktree has no assets/ folder, probably where the original archives belong. Provide them, then rerun the check: until then no texture or icon is verified.

## Comments

### 2026-12-28T17:23:51Z · @conductor

Covered: texture tickets, and soul-shards-play in step 8.
