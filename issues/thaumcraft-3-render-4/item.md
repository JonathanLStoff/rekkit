---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: render_arcane_bore must handle Message::BoreDig

The server sends it when the bore chooses a block, for the head's aim and the beam (sendDigPacket, TileArcaneBore:483). glue/net.rs has no handler and only logs it; render_arcane_bore.rs is still empty. tc::arcane_bore_dig::angles has the head's angles for each side.

## Resolution

### 2026-12-28T16:02:42Z · @conductor

In the ticket be1-render-bore.
