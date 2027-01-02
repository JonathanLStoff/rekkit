---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# spec: openblocks path hardness (OpenBlock default 1.0) not confirmed in the library source

the spec states a default that the library lines read do not show; the contract leaves the path hardness out until it is checked

## Resolution

### 2026-12-30T00:42:38Z · @conductor

Checked: OpenBlock's constructor sets hardness 1.0 (line 78) and BlockPath sets none. Decision 13.
