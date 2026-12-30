---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: radar screen updates every 20 ticks, not 10 while viewed

The viewer count is not known to the hook, so the dots and status refresh every scan (20 ticks) rather than about every 10 ticks while the screen is open.
