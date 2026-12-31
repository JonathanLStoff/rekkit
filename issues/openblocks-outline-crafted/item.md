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

# openblocks outline: a crafted golden eye is empty (damage 100), not fresh

Config.java 782-786: new ItemStack(goldenEye, 1, 100). The outline ('one fresh eye out') and the L5 attribute of golden_eye say fresh.

## Resolution

### 2026-12-30T02:34:57Z · @conductor

Corrected in 644d184c (Config.java 782-786).
