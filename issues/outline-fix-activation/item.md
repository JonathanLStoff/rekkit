---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# outline fix: activation crystals and master stone do not charge 100 LP; activation charges the ritual's cost

TEMasterStone.java:198 syphons getCostForActivation; ActivationCrystal.java:27 energyUsed is unused on this path.
