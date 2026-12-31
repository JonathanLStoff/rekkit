---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: a particle provider cannot make another particle or meet blocks

ParticleProvider::tick gets only its ModParticle. Vanilla's lava spark leaves smoke and collides; the infernal furnace's sparks (ClientProxy#furnaceLavaFx) need their own speed, so they use a provider and have no smoke and only an estimated ground. A lava particle that takes add_particle's velocity would do as well.
