---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: deferred
priority: normal
epic: thaumcraft-3
---

# thaumrust_3: Haste boots speed up mobs, the original only players

EventHandler.java:222, 243-248 is for players only; enchantment/haste.json uses attribute effects that any living wearer gets. Minor.
