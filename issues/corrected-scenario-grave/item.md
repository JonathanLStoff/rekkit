---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# corrected scenario: a grave item places a block with a tile entity

An empty grave saves no Items list; a stack goes in first. Passed in deG. In zz_death.json, same name after 'zzq '.

## Resolution

### 2026-12-30T20:08:04Z · @conductor

in grave.json, passes
