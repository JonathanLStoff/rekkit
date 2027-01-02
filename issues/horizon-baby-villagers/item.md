---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: a baby villager's mod profession skin is not drawn

mobs/render.rs:1399 skips the profession layer for babies, as vanilla does, so a baby with the wizard profession shows the biome skin only. Whether the original can have a baby wizard was not checked in the Java.
