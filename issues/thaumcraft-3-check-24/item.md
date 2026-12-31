---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check that sword_of_the_zephyr's enchantment tags exist in 26.4.1

minecraft:enchantable/melee_weapon and enchantable/durability were written from memory. If a name is wrong the sword silently gets no sharpness, knockback, looting or unbreaking at the enchanting table.

## Resolution

### 2026-12-28T21:15:19Z · @conductor

In ticket tc3-unit-tests.
