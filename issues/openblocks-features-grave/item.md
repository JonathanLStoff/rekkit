---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks features: grave_search has two clamp texts (2242 says 6..249, 2248 says 6..249 in the original and -58..313 in the port); remove the stale one

features.json grave_search lines 2242 and 2248 give different bounds for the same attribute; the port band is -58..313

## Resolution

### 2026-12-30T02:04:12Z · @conductor

The older of the two texts is taken out; the port's band is -58..313 (openblocks.parts/death.md line 95).
