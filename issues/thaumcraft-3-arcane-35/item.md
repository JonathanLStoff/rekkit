---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: arcane_ear is a full cube, the original is a base, post and four horns

BlockWoodenDeviceRenderer:68-107 draws ten boxes. The model is block/cube and the contract says shape full. The real shape also needs ss_core.png 45 and 61 (horns) and 60 (top while it gives a signal) extracted, and a lit state.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-b.
