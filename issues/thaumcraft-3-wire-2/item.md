---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: wire Known to players: login, save, death and sync

known.rs is pure logic. The engine side must keep one Known per player through death and a restart, call unlock_auto at login, send the whole list to that player only, and send the key (which queues the popup) when complete returns true. Skip if a ticket already covers it.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o3-research-player (its text names this issue).
