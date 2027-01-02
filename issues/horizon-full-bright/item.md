---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: full-bright particles for a mod's own type

The original draws sparkle, wisp and arc at light 240. A mod's particle is always Light::World (horizon-client-render/src/particles.rs:663, set_full_bright is not in the mod API or the json), so they are dark at night and in caves.
