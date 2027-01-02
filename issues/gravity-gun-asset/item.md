---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-5
labels:
- ticket
- mod:gravrust_gun
- step:5
- role:asset-smith
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: asset-map.json names source_archives

mods/gravrust_gun/asset-map.json names its archive in "source_jar"; make contract-check reads only "source_archives" (a list), so it finds no sheet and reports "icon: no gravigun/items.png in the archives of asset-map.json" for both guns. Replace the key: "source_archives": ["assets/direwolf20/mods/GravityGun1.4.7v2.zip"]. Change nothing else unless the check then shows a real difference in a slice or copy. Done when make contract-check MOD=gravrust_gun OWNER=content-author and OWNER=asset-smith list no icon or texture problem. Files: mods/gravrust_gun/asset-map.json.

## Comments

### 2026-12-28T16:59:52Z · @asset-smith

[asset-smith] done: asset-map.json now names its archive in source_archives; contract-check finds the sheet and lists no icon or texture problem.
Files: mods/gravrust_gun/asset-map.json
STATUS: done. Only the key changed (source_jar -> source_archives, a list). No texture or sound was added, changed or redrawn; slices and copies untouched. UNMAPPED: none reported by contract-check. GENERATED: none in this ticket. Passed: contract-check OWNER=asset-smith, contract-check OWNER=content-author, check-mods COMPLETE=1.

## Resolution

### 2026-12-28T16:59:52Z · @conductor

asset-map.json now names its archive in source_archives; contract-check finds the sheet and lists no icon or texture problem.
