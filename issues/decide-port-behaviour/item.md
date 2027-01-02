---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: downright-abject-wax
---

# Decide port behaviour for Java quirks in the farm controller

(1) a side that finds no ground keeps its old target list; (2) in HARVEST, the harvest result overwrites the windfall didWork flag; (3) windfall stacks are pushed to pendingProduce even after addProduce reduced them; (4) windfall also fills resource slots, harvests do not; (5) cachedBiome is never cleared. The spec records each as the Java does it; the port must choose.
