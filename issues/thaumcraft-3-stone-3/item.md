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

# thaumrust_3: stone golem screen's colour name should be 0xDDDDDD

GuiGolemStone.java:48 uses 14540253; ours uses 0xFDFDFD for every golem (hooks golem_screens.rs:424).

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
