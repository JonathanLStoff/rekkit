---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Shovel of the Earthmover digs its 3x3 in creative

Severity low. Owner: hook-engineer. Port: hooks/src/glue/items/tools.rs, digs(), has no creative check. Java: the 3x3 is in ItemElementalShovel.java:86-124, the block-destroyed callback. From memory of 1.4.7, the server does not call that callback for creative players, so only the struck block breaks; the vanilla source is not in assets/decompiled, so this is not confirmed. The creative branch at lines 107-112 of the Java suggests the author expected it to run. Fix: confirm against 1.4.7 first, then return early for a creative player.

## Resolution

### 2026-12-28T21:43:21Z · @conductor

In tc3-haste-air / tc3-axe-shovel; guests who open doors stay as a deliberate difference (spec).
