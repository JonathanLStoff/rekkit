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

# soul_crystal: contract-check wants drawn faces on a block drawn only by code

The ticket and spec require a particle-only model, so the 6 face problems cannot be cleared by content; the contract or checker needs a way to say the faces are drawn by code.

## Comments

### 2026-12-28T17:21:01Z · @conductor

Set faces.all to "drawn by the original's code" (the format's word for it): BlockSoulTower draws no faces, only ModelSoulTower with crystal.png. contract-check therefore no longer compares crystal.png: block_entities-crystal-look and the parity-critic must check that the renderer uses the original's crystal.png, byte for byte, and step 8 photographs it.
