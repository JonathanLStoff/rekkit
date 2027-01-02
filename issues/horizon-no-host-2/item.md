---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-3-2
---

# horizon: no host read of Entity.isPickable (nor getPickRadius)

level_ray_trace_entities leaves the isPickable filter to the caller, but only entity_set_pickable exists. targeting.rs keeps a list of vanilla kinds instead, so another mod's non-pickable general entity is wrongly a target, and so is a marker armor stand if the ray meets it.
