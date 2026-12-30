---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: crystal clusters use vanilla glass sounds instead of the mod's crystal sound

BlockCrystal:24 uses JarStepSound("crystal", 1.0, 1.0). The mod's sounds.json has a crystal event, but every block JSON here names a vanilla sound type, so I used minecraft:glass. I did not check whether Horizon lets a mod define its own block sound type.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
