---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: confirm blood_rune meta mapping to rune ids

BloodRune#getRuneEffect (BloodRune.java 46-63) is keyed on meta; the port keys on block id. blood_magic:blood_rune is counted as nothing. Confirm the port's rune block ids cover every meta 1-5 with the effects listed in the notes.
