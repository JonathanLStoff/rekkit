---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: check whether the brain jar should measure other players to the feet

TileJarBrain:60 uses the client's posY. The ticket puts it at the eyes, and the port now does so for all players. From memory, EntityOtherPlayerMP has yOffset 0 in 1.4.7, which would put other players at the feet; check against the 1.4.7 client. Affects only the edge of the 6-block reach.

## Resolution

### 2026-12-29T05:20:17Z · @conductor

Decided: keep. The ticket measures from the eyes; the difference is only at the edge of the 6-block reach for other players, and nothing in the decompiled mod settles it.
