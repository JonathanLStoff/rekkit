---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks outline: order of the auto enchantment table's tabs

The Java adds input, XP, output in that order; the outline says otherwise. Built as in the Java.

## Resolution

### 2026-12-30T23:55:02Z · @conductor

GuiAutoEnchantmentTable.getSlots gives input, xp, output. Outline corrected in both files.
