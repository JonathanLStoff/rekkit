---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: port IBptContributor save and load for tile-entity cells

BptBlueprint.readFromWorld calls saveToBluePrint for tile entities; the scan and build skip that data.

## Comments

### 2026-12-24T23:33:59Z · @conductor

Also open from buildcraft-model-robot (closed for its timing): postProcessingList, the pass after the last block, is not ported.

### 2026-12-24T23:41:31Z · @conductor

Done 2026-12-24 in glue/bpt_blocks.rs: materials by drops, halves, liquids, pipes with wires and gate, workbench and filler grids, refinery filters, signs. Not kept: other block entity data (it would copy tanks and stores for free, as the original's default did) and a filler's box. Its live scenario has not run.
