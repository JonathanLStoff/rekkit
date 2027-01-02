---
created: 2026-12-24
updated: 2026-12-24
type: bug
status: fixed
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm redstone triggers are offered on every pipe and redstone actions per non-pipe neighbour

Trigger::Redstone is put on every gate from TileGenericPipe line 341 and Action::Redstone from DefaultActionProvider per neighbour; the outer conditions were not traced in full.

## Comments

### 2026-12-24T23:33:45Z · @conductor

Done in the working tree 2026-12-24: gate green and contract-check clean. Its live scenario has not run (Minecraft 26.4.1 is not on this PC).
