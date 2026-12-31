---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: poison and regeneration immunity come from the template, not the tags

Mob::can_be_affected (mobs.rs:5857) reads kind.flags.undead, set from the template's species, not immune_to_poison / immune_to_regeneration. The golems (zombie template) and the wisp (phantom template) are not undead in the Java, yet refuse both effects; data cannot change it.
