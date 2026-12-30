---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: 'keeps its fuse and block through a chunk reload [b]' passes only through chained explosions

Role test-smith. It passed, but reload_chunk spends about 70 loaded ticks after 40 waited, so the ores armed first are gone; what it finds afterwards must be armed later. Use the frozen reload of 'goes on with its fuse after a chunk reload' once that has passed live.

## Resolution

### 2026-12-28T01:34:10Z · @conductor

Folded into nether-ores-no-kill.
