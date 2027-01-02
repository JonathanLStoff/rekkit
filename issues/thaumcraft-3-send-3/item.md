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

# thaumrust_3: send and handle the other messages (bore dig, aura node/transfer/gone, wisp zap, sparkle, bubbles, research finished, all finished)

Their codecs are in src/net.rs, but nothing sends them and `receive` in hooks/src/glue/net.rs has no handler for them. The tickets that own aura_sync, net_effects, research, the bore and the wisp must add both; the networking popup, Thaumonomicon and sparkle scenarios depend on it.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o3-net-effects (its text names this issue).
