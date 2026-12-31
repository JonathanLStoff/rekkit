---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: crystal blocks use glass sounds, the original has its own 'crystal' sound

BlockCrystal:24 uses JarStepSound('crystal', 1, 1). sounds.json has 'crystal', but I found no block data in the port that names a mod sound type, so minecraft:glass stands in; the hooks could play thaumrust_3:crystal.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
