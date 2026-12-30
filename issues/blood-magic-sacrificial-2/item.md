---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: sacrificial knives' plain click has no fizz sound or redstone particles

SacrificialDagger.func_77659_a and CreativeDagger.func_77659_a (lines 87-107 / 51-71) play random.fizz at volume 0.5, pitch 2.6 +/- 0.8, and spawn 8 reddust particles round the player; glue/sacrifice.rs does neither.
