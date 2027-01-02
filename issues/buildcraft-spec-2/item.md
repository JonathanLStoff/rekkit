---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: spec 2.2 and the wood ticket say the wood buffer caps at 1000 mB; the Java reaches 2000

PipeLiquidsWood.doWork adds 1000 mB when the buffer is at most 1000, so the buffer can reach 2000. liquid_kinds follows the Java; the planning text should say so, or the Java rule should be decided.

## Comments

### 2026-12-24T23:33:49Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
