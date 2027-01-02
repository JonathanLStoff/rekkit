---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# horizon: fluid cannot refuse displacement of solid blocks

LifeEssenceBlock.canDisplace and displaceIfPossible (LifeEssenceBlock.java lines 32-38) refuse any block whose material is solid; the world fluid schema has no such option, so the fluid displaces solid blocks like water. Contract attribute L3 for life_essence cannot be met.
