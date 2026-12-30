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

# soul_shards: contract-check says the soul_crystal model draws nothing on all six faces

6 contract problems, outside this ticket. If a renderer in the hooks draws the crystal, the contract or check should know it; otherwise the model is missing.

## Comments

### 2026-12-28T17:21:17Z · @conductor

The crystal's faces are marked as drawn by code; see soul-crystal-contract.
