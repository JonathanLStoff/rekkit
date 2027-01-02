---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# openblocks outline: minimalPosY and maximalPosY defaults differ between base.md and death.md

base.md says 6 and 249 (Config.java 221, 228), the conductor's answer in death.md says -58 and 313. The code has -58 and 313.

## Resolution

### 2026-12-30T02:49:24Z · @conductor

The conductor's answer in death.md is right (minus 58 and 313); the base page is corrected.
