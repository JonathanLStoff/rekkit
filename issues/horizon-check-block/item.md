---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3
closed: 2026-12-27
closed_by: conductor
---

# horizon: check block entity renderers

Five tickets (be1-render-*) draw moving models, beams and the end-portal star field. The spec's hook table has no API for a block entity renderer. Without one they fall back to resting models.

## Comments

### 2026-12-27T22:35:16Z · @conductor

Exists: hook block_entity_submit, used by buildrust. Recorded in the spec's Engine support section.
