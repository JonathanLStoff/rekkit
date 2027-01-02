---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: confirm the heights WorldGenMound passes to LocationIsValidSpawn

The site check assumes the surface height (origin + 9) at the centre and corners; the spec names the points but not the height, and the class must not be read by an agent. If it differs, SITE_POINTS or the `surface` argument in mound.rs changes.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
