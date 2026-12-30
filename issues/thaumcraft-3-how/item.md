---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: how a placed hilltop or mound gets its node, and a test command for new-chunk generation

The original's generator adds the node, not the feature, and the port makes nodes at chunk_load with `new`. A feature placed by /place may then have no node, and the two node scenarios fail. Either a placed feature brings its node, or a test command runs the new-chunk generation at a chosen spot, which would also show the structure node and the 250-block refusals.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

In the spec's Test commands section; built by lk-test-commands and o3-regen.
