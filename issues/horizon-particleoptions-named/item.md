---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: ParticleOptions::named is in the docs but not in the source

hooks/register_particle_providers.rs and register_particle_groups.rs tell mods to use ParticleOptions::named("mymod:x"); client/particles.rs has no such function. render.md gives ParticleOptions::simple(r.particle_key(..)) instead.
