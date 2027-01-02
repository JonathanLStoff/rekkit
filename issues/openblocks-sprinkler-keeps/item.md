---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: the sprinkler keeps its own copy of the support rule

src/machines/sprinkler.rs#carries does nearly what src/base/carries.rs does now; I left it because the folder was not named in the finding.

## Resolution

### 2026-12-31T09:41:07Z · @conductor

Done in 2c83a0710: the sprinkler uses src/base/carries.rs, its own copy is deleted. Played (fx9g, and the older sprinkler scenarios in fx9e).
