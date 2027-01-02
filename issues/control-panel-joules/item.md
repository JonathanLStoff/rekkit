---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# control panel joules on the screen refresh only on a sync (status change or a button/field edit), not every few ticks

Java sends the energy packet every 3 ticks while a viewer is open (launchers.md:84-85). The port syncs in panel_tick only when status or inaccuracy changes, so the joules line can lag while charging.
