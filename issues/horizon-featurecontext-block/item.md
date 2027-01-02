---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: FeatureContext::block_entity is not backed

horizon-mod-vocab/src/world/feature_type.rs: 'Not yet backed: always false'. A generated spawner or chest cannot be filled by its feature; the mod does it from a later level tick with a saved list.
