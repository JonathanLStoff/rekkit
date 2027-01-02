---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: open
priority: normal
---

# horizon: a block cannot say that its sides carry nothing

## Description

## Comments

### 2026-12-30T22:46:59Z · @conductor

In the game a block answers getBlockSupportShape on its own; Horizon takes the collision shape. OpenBlocks: the auto anvil and other see-through blocks with a full box carry torches, in the original they do not (Block.isSideSolid asks isNormalCube).
