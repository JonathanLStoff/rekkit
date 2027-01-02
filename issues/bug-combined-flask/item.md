---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# bug: combined flask stores amplifier in durationFactor in the original

CombinedPotionRegistry.applyPotionEffect re-wraps the result as AlchemyPotionHelper(id, duration, 0, amplifier), so the original's amplifier is 0 and the duration is multiplied by 2.6666667^amplifier. Spec says amplifier = average concentration; port follows the spec. Decide which the scenarios expect.
