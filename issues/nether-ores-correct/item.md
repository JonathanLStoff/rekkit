---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: correct spec sections 2.5, 2.6 and 7

2.5: a called block frees two hellfish, not one. 2.6: the vein is not today's vanilla formula. 7: minecraft:ore features cannot be used, because by the simulation they place nothing at size 2; and biome modifiers do not read load conditions.
