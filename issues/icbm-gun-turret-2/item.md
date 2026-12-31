---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: gun turret scans too far up and down

hooks/src/glue/sentry/turret.rs scan() uses the full range on y; the spec's getTargetingBox is y - 5 to y + 5.
