---
created: 2026-12-24
updated: 2026-12-24
type: feature
status: done
priority: normal
epic: buildcraft-3-code
closed: 2026-12-24
---

# buildrust: confirm the assembly GUI output click plans or cancels, as handleSelectionMessage does

Assembly::click is a toggle that is assumed from the outline; TileAssemblyTable.handleSelectionMessage was not read because the read budget ran out.

## Comments

### 2026-12-24T23:37:00Z · @conductor

Read in the Java 2026-12-24: GuiAssemblyTable 99-105 and TileAssemblyTable 239-257: a click plans, a second one cancels, as click() does.
