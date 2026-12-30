---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-3-2
---

# horizon: a shadow radius for a mod's EntityRenderer for balkons_weaponmod

Needed for: Dynamite entity, shadow 0.2. Missing: EntityRenderer has no shadow. Proposed hook: fn shadow_radius(&self, entity: &EntityRenderState) -> f32. Workaround: drawn without a shadow.
