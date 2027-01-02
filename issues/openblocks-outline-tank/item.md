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

# openblocks outline: tank 'a tank below is filled first (column order)' does not match the Java

TileEntityTank.fill -> fillColumn (lines 380-391): the clicked tank is filled first and the overflow goes UP to y+1; drainFromColumn (353-369) drains the tank above first. The below-first part of the attribute is not what the Java does. Scenario B 'a full lower tank passes a held bucket's fill up to the empty tank above' proves the Java's version; the attribute text is kept as the features file has it.

## Resolution

### 2026-12-30T01:35:05Z · @conductor

Corrected: a fill goes into the clicked tank first, the rest up the column; a drain takes the tank above first.
