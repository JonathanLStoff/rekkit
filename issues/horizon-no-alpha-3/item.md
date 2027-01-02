---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: no alpha for model_part

BlockEntityDrawContext::model_part takes only an RGB tint. The original fades a whole model by health (RenderGolemBase:55), which now needs ten textures made at run time and the faces drawn one by one.
