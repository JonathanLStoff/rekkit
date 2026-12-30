---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: icbm-3-code
closed: 2026-12-28
---

# Hand-held rocket launcher: fired missile not found near the player

In game, after right click with rocket_launcher charged to 100000 J and one condensed or incendiary missile, no icbm_missile item_display is within 16 blocks of the player (and none within 32 of the origin). Check that the launch spawns the missile at the launcher and that the 5000 J charge and the item use happen.
