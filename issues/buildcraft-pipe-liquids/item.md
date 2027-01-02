---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: pipe_liquids_emerald contract L3 is still pending; Java is read

PipeLiquidsEmerald extends PipeLiquidsWood, sets flowRate 40 and travelDelay 4, and pulls like wood. The contract's L2 says assumed wood-like and L3 says pending; both should now say this.

## Comments

### 2026-12-24T23:33:48Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
