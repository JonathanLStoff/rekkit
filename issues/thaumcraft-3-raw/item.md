---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: raw iron, gold and copper have no aspects

Config.java:1913, 1930 and 2864 give the picked-up ore aspects; ours has entries for the ore blocks only. First confirm in game that mining drops the raw items and that they show no aspects, then choose the amounts.

## Resolution

### 2026-12-29T07:59:17Z · @conductor

tc3-late-raw
