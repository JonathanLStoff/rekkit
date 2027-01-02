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

# thaumrust_3: draw the aura transfer between two nodes on the client

Message::AuraTransfer is sent and decoded, but the client node store has no place for a transfer and glue/client/node_sparks.rs is still empty, so glue::net::receive only logs it. The node sparks ticket must add its arm there (drawn only with the Goggles of Revealing on).

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket o2-aura-render.
