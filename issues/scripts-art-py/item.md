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

# scripts/art.py: read_png cannot read interlaced PNGs, which crashes contract-check

Several original Thaumcraft GUI sheets are interlaced. One such file stops contract-check for the whole mod with a traceback, and the message gives only the bit depth (8), not the interlacing.

## Resolution

### 2026-12-28T07:35:06Z · @conductor

Done since, or the same as another issue or ticket (tc3-content-loose-2, tc3-models-a, tc3-models-b, tc3-fixes-a).
