---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic outline: ritual_crusher fortune comes from helpers performEffect never calls

RitualEffectCrushing.java:178-220 (isSilkTouch, getFortuneLevel) are unused; the reagents are read in performEffect
