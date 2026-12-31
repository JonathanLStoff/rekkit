---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3-4
---

# thaumrust_3 contract_b: black_warded_stone clears the inventory after the wand drop, which can wipe an early pickup

In its three wand scenarios `clear @s` runs 20 ticks after the wand drops the item. The drop drifts and can be picked up after about 10 ticks, so it may be cleared before expect_item ==1 and fail at random. This is reasoned, not observed. Move the clear before the wand `use`, as in the cyan, light gray, gray, pink and lime files. The other contract_b warded stone colours were not opened and should be checked for the same order.
