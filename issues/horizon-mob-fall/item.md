---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: mob fall immunity ignores the fall_damage_immune tag

Flags.fall_immune is a species list (species.rs:1216); the only use of minecraft:fall_damage_immune found is for items (item_hurt.rs:52), so a content mob or data pack cannot use it.
