---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# Incense sprite: Java uses baseIncenseItem for all five metas, not baseIncenseItem<Name>

ItemIncense.doesIncenseHaveUniqueTexture returns false (:114-116), so registerIcons (:36-44) gives the base icon to every meta. The features/outline per-meta sprite names (Woodash, Byrrus, Livens, Viridis, Purpura) do not exist as used. Fix the features entry and the port.
