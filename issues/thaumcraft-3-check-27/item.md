---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: check the magic mirror's motes against the original

TileMirror.java:254 makes 3 azx particles, black, scaled by 0.5, moving 0.05 a tick away from the wall, their number following the particle setting. We send 3 black minecraft:entity_effect particles from the server: azx is not identified, the half size and the particle setting are not applied, and the engine's particle may not keep the given motion. An exact copy needs a message in src/net.rs and a client-side particle.
