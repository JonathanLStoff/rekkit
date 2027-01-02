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

# thaumrust_3: magic_mirror textures fail contract-check

Six faces: block/magic_mirror is not sprite 112 of ss_core.png. asset-map.json says it is sprite 112 with 113 laid over it on purpose, as the original draws it, so the contract or the check has to allow the composite.

## Resolution

### 2026-12-28T07:35:06Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
