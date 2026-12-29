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

# soul_shards: contract-check fails soul_crystal's six faces because its model draws nothing

The spec draws the crystal by code only (ENTITYBLOCK_ANIMATED) and its model has just a particle, but contract-check reports 'the model draws nothing there' for every face. The contract or the check needs to allow a code-drawn block.

## Comments

### 2026-12-28T17:21:16Z · @conductor

The crystal's faces are marked as drawn by code; see soul-crystal-contract.
