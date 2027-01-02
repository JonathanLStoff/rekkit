---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: section 8 lacks register_entity_render_state_modifiers

An entity renderer gets no host, so it cannot read the synced block state by itself, as the entities part's text implies; the modifier hands it over.

## Resolution

### 2026-12-28T15:37:05Z · @conductor

Section 8 corrected.
