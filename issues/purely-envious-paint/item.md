---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 contract: the summoned firebat's bite scenario must hit for 3, not 1

EntityFireBat.java:153-156: it hurts itself for 2 every tick without a target, so a hit of 1 is refused unless it lands before the bat's first tick. A race: passes alone, fails in the full run. A hit of 3 is larger than the last damage and should land; to be played by the test-smith.

## Resolution

### 2026-12-29T02:22:22Z · @conductor

Done: scenarios corrected or added and played; the driver walks up to a creature and checks its aim before it clicks.
