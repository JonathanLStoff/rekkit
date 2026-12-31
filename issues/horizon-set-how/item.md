---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: set how long a mob counts as recently hit by a player

A summoned firebat marks what it attacks as recently hit by a player for 60 ticks (EntityFireBat:235-237), so its kills give experience and player-only drops. I found no setter; merging the victim's data would reset its hurt cooldown.
