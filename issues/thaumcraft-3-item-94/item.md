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

# thaumrust_3: item models do not use the overlay layers

The item definitions of research_notes, discovery, essentia_phial, thaumometer and the golem placers draw only the base sprite. They need research_notes_overlay, discovery_overlay and essentia_phial_overlay (tinted by aspect), thaumometer_needle, and golem_core_overlay_<core> for cores 1-4; the textures now exist in textures/item. Content-author's files.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
