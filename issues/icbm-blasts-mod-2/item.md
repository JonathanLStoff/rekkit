---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm blasts/mod.rs: an Act for damage from a falling block (DamageSource.fallingBlock), not explosion damage

EFeiBlock#g hurts a living body with fallingBlock damage; Act::Hurt deals explosion damage, so the glue cannot hurt with the right source.
