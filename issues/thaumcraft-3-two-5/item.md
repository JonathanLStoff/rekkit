---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: two damaged wands can be combined to repair them

ItemWandBasic sets canRepair = false and isRepairable() = false (from the ticket; the Java was not on this machine). The wands of fire, frost, lightning, excavation and equal trade have minecraft:max_damage and minecraft:damage (content/data/thaumrust_3/horizon/item/wand_of_*.json), and horizon/crates/horizon-client/src/crafting/repair_item.rs:23-34 lets two such stacks combine in the crafting grid unless an ItemPart::is_combine_repairable refuses. No file in mods/thaumrust_3/hooks/src has one. Found by reading, not played. Fix: answer false for the five wands, and check anvil and grindstone, which were not looked at. Then add a unit test.

## Resolution

### 2026-12-29T02:22:39Z · @conductor

Done by a later ticket or contract change; the gate passes.
