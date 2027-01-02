---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: NoGravity of a thrown entity is not synced to clients

lan_projectile_states (game/network/lan_entities.rs) sends no metadata 5 for thrown projectiles, and remote_projectile_data (game/network/remote_projectiles.rs) applies it to arrows only. After EntityRef::set_no_gravity(true) the client's copy still falls and snaps back every 10 ticks. thaumrust_3 works around it in its renderer (projectiles.rs rest_at / draw_at_rest); culling and hitbox still follow the falling copy.
