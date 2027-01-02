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

# outline: tank item's name is not '<fluid name> filled tank'

ItemTankBlock#func_77653_i (ItemTankBlock.java:37-47) returns StatCollector of tile.openblocks.tank.filled.name, and the lang has tile.openblocks.tank.filled.name=%s Tank with fluid.OpenBlocks.xpjuice=Liquid XP, so a filled tank is named 'Liquid XP Tank'. The features attribute 'name is '<fluid name> filled tank' when it holds fluid' is wrong; the contract keeps its covers text but tests 'Liquid XP Tank'.

## Resolution

### 2026-12-30T01:29:55Z · @conductor

Corrected from the jar's language file: '%s Tank', so 'Liquid XP Tank'.
