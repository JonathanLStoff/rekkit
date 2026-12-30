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

# thaumrust_3: marker models must use marker.png with marker_colour.png tinted over it

The 16 models/block/<colour>_marker.json name block/<colour>_marker_all, which does not exist. The original draws sprite 64 (marker) untinted and sprite 65 (marker_colour) over it in the marker's colour. I found no thaumcraft-3 ticket naming models/block/white_marker.json.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-models-b.
