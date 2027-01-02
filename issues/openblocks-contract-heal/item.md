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

# openblocks contract heal: the L1 scenario's expect_block can never match

openblocks:heal[^a-z] needs a character after the id; a block without properties is reported as plain openblocks:heal. Use openblocks:heal$ (twice in the scenario). Other contracts of blocks without properties may have the same pattern.

## Resolution

### 2026-12-30T04:06:40Z · @conductor

Corrected and played.
