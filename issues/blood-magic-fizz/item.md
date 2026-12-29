---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: fizz sound on crystal and blank spell use not played

Java plays random.fizz on both uses (BlankSpell.java:66, ItemComplexSpellCrystal.java:62); the sound id form for the port was not checked.
