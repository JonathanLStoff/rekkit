---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# bug: BloodMagic CombinedPotionRegistry.getResultantPotion uses getdurationFactor() for the second duration

AlchemyFlask/CombinedPotionRegistry.java:127 multiplies potE2.getdurationFactor() where potE2.getTickDuration() is meant. Port uses the intended formula; confirm the intent before the flask scenarios are written.
