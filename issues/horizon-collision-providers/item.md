---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: collision for a provider's particle

ParticleProvider::tick has no level, so sparkles from blockSparkle and wisps (noClip false in FXSparkle and FXWisp) pass through blocks instead of stopping at them.
