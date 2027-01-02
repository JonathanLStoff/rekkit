---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: the alembic's icon shows it from the other side

BlockCrucibleRenderer.java:18-22 draws it with the pipe to the back left and a quarter block lower; ours has the block model's default display with the pipe to the front right. Give the item its own display and compare with a picture of the original first.

## Resolution

### 2026-12-29T09:33:21Z · @conductor

tc3-fix-small
