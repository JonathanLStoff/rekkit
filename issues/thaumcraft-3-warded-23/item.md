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

# thaumrust_3: warded_glass explosion resistance is 999, the warded stones' contract says 599.4

content/data/thaumrust_3/horizon/block/warded_glass.json and obsidian_tile.json have explosion_resistance 999.0. The warded stone contract converts setResistance(999) to 999 * 3 / 5 = 599.4 in the 1.4.7 engine. Check both blocks' Java and contracts and use one conversion; I did not read theirs.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
