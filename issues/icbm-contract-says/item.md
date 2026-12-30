---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: contract says tile entity explosiveID, the block id carries the kind

Contract L5 for all 23 blocks asks for a tile entity explosiveID; this build keeps the kind in the block id and facing in a block state, no block entity. Conductor to confirm or amend the contract.
