---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: tell whether a fluid tick is pending at a position

The original freezes only water that has settled (EntityFrostShard:340). The level host has no query for a scheduled fluid tick, so projectiles.rs works it out from the neighbours' heights.
