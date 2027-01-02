---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: downright-abject-wax
---

# forustry: CircuitBoard.readFromNBT discards the default layout (layout stays null, getSocketType then fails)

CircuitBoard.java readFromNBT calls getDefaultLayout() without assigning it; a board with no or unknown layout keeps layout null.
