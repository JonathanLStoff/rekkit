---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# crane_control outline: 'canHarvestBlock false: breaks nothing' overstates the Java

ItemCraneControl.java 118-120 (func_150897_b) only returns false for canHarvestBlock: the control still breaks a stone by hand, it is the drop that is lost (no item, unlike a diamond pickaxe). The outline's 'breaks nothing' should read 'drops nothing from a stone it breaks'. The covers text was kept word for word as the ticket requires.

## Resolution

### 2026-12-30T02:10:11Z · @conductor

Corrected: ItemCraneControl line 118 only refuses the harvest, so a stone breaks slowly and drops nothing; the outline and the attribute say so.
