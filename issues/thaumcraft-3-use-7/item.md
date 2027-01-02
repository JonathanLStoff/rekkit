---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: use the mod's sparkle in special_items.rs and magical_trees.rs

Both still make minecraft:dust in place of the sparkle, in files this ticket does not own. magical_trees::animate can call particle_light::sparkle directly; special_items::trail is sent by the server and should move to client_tick_post as in projectiles.rs, so that it follows the client's setting.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
