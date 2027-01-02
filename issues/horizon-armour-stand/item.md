---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: an armour stand never fires entity_inside

armor_stands.rs:1828 applies only the honey slide and the sticky blocks where vanilla runs Entity.applyEffectsFromBlocks, so a mod's block (the arcane pressure plate) never hears of a stand in it. Items, pigs and players do fire it.
