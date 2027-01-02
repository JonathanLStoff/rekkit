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

# thaumrust_3: test command that runs the hilltop or mound new-chunk step at a position

The node over the stones and in the mound is made by ThaumcraftWorldGenerator#generateSurface, not by the feature or template, so /place cannot be expected to make it. Without the command those two scenarios fail on a right port, and the mound's site check has no scenario. Once it exists, the test-smith should change both scenarios to use it.

## Resolution

### 2026-12-28T03:15:25Z · @conductor

In the spec's Test commands section; built by lk-test-commands and o3-regen.
