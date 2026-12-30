---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_rust: a fire elemental's hit can shorten a longer burn

glue/demon.rs inflict() sets the fire ticks without comparing with those left, as the melee path did.
