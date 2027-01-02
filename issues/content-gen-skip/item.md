---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# content-gen: skip outline entries with shared_with (still writes thaumrust_3's tin, silver and lead nugget files)

Already open as content-gen-writes. In this run content-gen still listed the three nuggets as its own and asked for horizon/item JSON, so the files deleted here will come back on its next run. Their textures and asset-map slices are then unused too and can go with the fix.
