---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# forestry: soldering error check counts only the first sockets tube rows, the solder action counts all four

ItemInventorySolderingIron.getErrorStates uses slots 2..2+sockets-1, onSlotClick/getCircuits use all four tubes; a stray tube in a higher row blocks soldering with a misleading NO_CIRCUIT_LAYOUT.
