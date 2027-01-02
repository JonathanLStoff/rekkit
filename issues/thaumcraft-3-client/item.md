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

# thaumrust_3: client code must read the server's options through glue::net::client_config

Nothing calls it yet. Client-side warded block mining, the Thaumonomicon cheat sheet and the research table's displayed chances must use it instead of config::current, or a client whose config differs from the server's shows the wrong behaviour. Server code keeps config::current. The callers are in files of other tickets.

## Resolution

### 2026-12-28T06:33:30Z · @conductor

Settled since, a decision already taken (no creative tab entry, as the original), or the same as another issue.
