---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: pure Missile needs a detonating() getter

missile::others sets Seen.detonating false, so anti-ballistic cannot see a missile already exploding (Java setExplode).
