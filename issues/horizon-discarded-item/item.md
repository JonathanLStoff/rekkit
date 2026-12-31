---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: a discarded item entity still ticks, merges and is taken by hoppers until the next sweep

entity_discard only pushes Target::Item to persist.removals. When a mod discards an item in level_tick_post, tick_dropped_items (items/item_entities.rs) and suck_item_entities (blocks/machines/mod.rs) run before native_leaves_flush and never ask target_removed, as the orb tick does. Its stack can go into a neighbour or a hopper after the mod used it, which duplicates items. The mod works around the merge, but cannot stop the hopper.
