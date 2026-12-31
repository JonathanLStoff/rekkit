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

# thaumrust_3: water and rain hurt the firebat

The blaze template sets Flags.water_sensitive (species.rs:1274), and ai.rs:3221 then deals 1 drown damage in water or rain. EntityFireBat (7-297) has no such rule. firebat.rs `harmless` lets drown through, rightly for real drowning, so the fix must tell the two apart. Found by reading, not seen in game.

## Resolution

### 2026-12-28T21:37:47Z · @conductor

Scenario taken over, or in tc3-mob-harm.
