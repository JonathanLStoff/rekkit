---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# inrustrialcraft_2: check the reinforced door's open models are rotated

Its blockstate gives open variants the same y as closed ones. Vanilla turns open left-hinge models by +90 and right-hinge ones by -90, so an open door probably looks closed. Its models were not read.
