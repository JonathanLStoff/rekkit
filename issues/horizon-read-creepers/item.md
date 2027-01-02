---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: read a creeper's fuse direction (Creeper.getSwellDir)

AIAvoidCreeperSwell#a:34 asks for it. No call gives it, so goals_common.rs infers it from the creeper's saved key and its running goal, which breaks if the goal is renamed.
