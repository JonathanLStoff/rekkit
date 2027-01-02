---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: a client copy's entity_size is not asked again when a mod's synced value changes

EntityRef::refresh_dimensions answers false on a client (game/modding/entity_sizes.rs:330), and a tracked copy is asked only when its pose or vanilla size changes. So the client's box of an angry giant (aiming, hitbox outline) stays that of a calm one, 3.96 blocks, while the server's grows to 5.76.
