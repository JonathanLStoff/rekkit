---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: a mob's attack swing is not in LivingRenderState

LivingRef::swing starts a swing that clients animate, but a custom EntityRenderer cannot read its progress, so each mod must sync its own.
