---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: confirm the rune block state names

RuneKind states are written lowercase (blank, water, fire, earth, air, dusk, dawn), which is an assumption. No contract names the rune state. Check against the block's registered states before the contract check.
