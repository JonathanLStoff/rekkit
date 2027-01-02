---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: let a mod's client particle pass the engine's distance and setting limits

ClientHost::add_particle_data always goes through add_with without override_limiter (particles.rs:1737): nothing beyond 32 blocks (the original shows wisps to 50), a third fewer on decreased on top of the original's own halving, and no wisps on minimal, where wispFX, wispFX2 and wispFX3 do not look at the setting.
