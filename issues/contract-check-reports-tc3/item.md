---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check reports cinderpearl and shimmerleaf cross models as drawing nothing on all six faces

make contract-check MOD=thaumrust_3 OWNER=content-author lists 'face north..down: the model draws nothing there' for both plants. cinderpearl's model is a cross, which has no cube faces, so the check or the contract's face list looks wrong rather than the model. Their files belong to the blocks ticket.
