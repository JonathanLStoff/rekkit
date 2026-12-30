---
created: 2026-12-29
updated: 2026-12-29
type: improvement
status: open
priority: normal
labels:
- role:test-smith
- follow-up
---

# harness: a scenario step that reads an item's tooltip lines

## Description

From forestry-p12-bees3: the habitat locator's contract has a tooltip attribute (the biomes found) and no run_part.py step can read a held or slotted item's tooltip, so make contract-check MOD=forestry keeps 1 problem for it. Wanted: an expect step returning the tooltip lines of the item in a slot or hand.
