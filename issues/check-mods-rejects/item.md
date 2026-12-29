---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# check-mods rejects block properties occludes and render_shape

Blocks soul-shards-soul-11, and soul_cage's ticket also needs occludes false. The SDK copy under mods/rustpower_2/.horizon has both in BlockProperties. Find out whether the checker's list is out of date or the pinned Horizon lacks them (then it is a horizon: gap), and confirm the JSON spelling of render_shape.

## Comments

### 2026-12-28T17:09:38Z · @conductor

Fixed in 91f9fe86: the checker's list was out of date; the pinned engine has both fields.
