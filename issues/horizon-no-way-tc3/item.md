---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: no way to leave out the level badge for a mod profession

mobs/render.rs:1401 draws profession_level/<stone..diamond> over every profession but the nitwit; the original wizard has no badge. The contract notes accept this and do not test it.
