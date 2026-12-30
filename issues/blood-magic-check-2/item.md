---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: check spell_table explosion_resistance 5.0

1.7.10 setResistance(5) gives an effective 3.0 (stone setResistance(10) is 6.0 today). The contract and block file carry the raw 5.0; other blocks of the mod may do the same. Not verified across the mod.
