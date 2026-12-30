---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: let a mob's way finding pass closed fence gates

The original's golems plan through closed fence gates (TCPathFinder#func_82565_a:212, AIDoorInteract#findUsableDoor). The engine has a door flag per mob and I found none for gates, so a golem probably takes another way or none. The opening code handles gates once the way leads through one. Not confirmed in play.
