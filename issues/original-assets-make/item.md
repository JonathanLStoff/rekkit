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

# original assets: make original-assets MOD=openblocks lists none

The face path openblocks/textures/models/target.png is assumed; the asset list cannot confirm it, so the contract-check texture comparison may fail for a path reason.

## Resolution

### 2026-12-30T00:42:37Z · @conductor

Checked in the jar: assets/openblocks/textures/models/target.png exists. The list fills when base-textures writes the asset map.
