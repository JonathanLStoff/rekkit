---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# horizon: none found for minecart drops; joined relies on entity_join_level of minecraft:item with loaded_from_disk false

Confirm in game that a broken minecart's drop arrives as a fresh minecraft:item join (rustyrails relies on the same). If the engine gives no drop join for a removed cart, the drop must come from a loot hook instead.
