---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-4
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards spec: does the forge's front go dark a tick later without an input?

The spec says that without new fuel or an input the front goes dark one tick after the last smelt, and the code does that. In TESoulForge#g, though, wasBurning is false in that next tick, so the redraw at 141-142 is skipped and the one at 128-129 needs an input that can cook. With no such input nothing in g() redraws the block, so the original's front may look lit until something else updates it. doBurnRecipe and burnFuel were not read. Decide whether to keep the spec's rule and record it as a deliberate change.

## Resolution

### 2026-12-28T19:43:34Z · @conductor

Kept: the port redraws the front when the fire is out; the original's stale front was a missed redraw. Written into the spec as a deliberate difference.
