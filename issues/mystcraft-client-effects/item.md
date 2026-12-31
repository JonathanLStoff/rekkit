---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_a-client-fx
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-client', '@mystcraft-contracts-b-22']
---

# mystcraft: Client effects: link panel overlay, link particle, liquid and portal textures, sound loader

Port the link panel overlay and particle, the two animated sheets and the sound copy-and-register step. Done: the link panel draws when opened; both sheets animate; a missing sound file logs and loading continues.

Size: ~120k tokens.
Covers: link_panel_disarm, link_particle, texture_liquid_fx, texture_portal_fx, sound_loader
Read first: spec Client
Java: LinkRendererDisarm#render, ParticleHelper#spawnParticle, TextureLiquidFX#a, TexturePortalFX#a, SoundHandler#onSoundLoad
Files: mods/mystcraft/src/client/link_fx.rs, mods/mystcraft/src/client/textures.rs, mods/mystcraft/src/client/sounds.rs
