---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-3-2
---

# contract_check: a block drawn only by code (soul_crystal) is reported as drawing no faces

The spec says the crystal is drawn by code only, so its block model has just a particle, yet contract-check reports six 'the model draws nothing there' problems for content-author. They will remain unless the check allows render_shape ENTITYBLOCK_ANIMATED or the contract says the faces are drawn by a renderer.
