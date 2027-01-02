---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# contract-check reports gravigun/items.png missing though it is in GravityGun1.4.7v2.zip

Blocks the icon check of both guns, so contract-check cannot be clean. The zip contains the entry name gravigun/items.png and asset-map.json's source_jar points at that zip. Find why the checker does not see it, then rerun make contract-check MOD=gravity_gun OWNER=content-author.

## Resolution

### 2026-12-28T17:30:10Z · @conductor

Solved: asset-map.json now names source_archives; contract-check reads the icons.
