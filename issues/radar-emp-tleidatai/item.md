---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: achingly-humdrum-wall
---

# radar_emp: TLeiDaTai#callMethod never increments count, so getEntities and getBlocks keep only the last hit

Java overwrites x_0/y_0/z_0; port must increment per entry (radar_emp.md line 77 still says not read).
