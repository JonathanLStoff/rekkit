---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: obsidian-pressure-plates-6
---

# horizon: whether an entity ignores block triggers, for obsidian_pressure_plates

Needed for: spec 2.2, an entity that ignores plates does not count. Missing: make hook-find finds no host method for Entity.isIgnoringBlockTriggers. Proposed: fn entity_ignores_block_triggers(entity) -> Option<bool>. Workaround: plate.rs names minecraft:bat, so another mod's mob that ignores plates would press a mossy one.
