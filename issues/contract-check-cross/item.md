---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check: a cross model with faces in its contract always fails

Both saplings have shape cross and faces {all: ...}, and the checker says 'the model draws nothing there' for all six directions (12 lines) although minecraft:block/cross draws the right sprite. It should compare the cross texture with 'all'. Dummy face textures in the model would only hide it, so none were added. Shimmerleaf and cinderpearl will probably meet the same.
