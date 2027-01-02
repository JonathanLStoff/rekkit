---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-8
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards spec: 'Spawned mobs on Horizon' says each entity type file is only a template

planning/mods/oxidized_shards.md, section 'Spawned mobs on Horizon', says each file is just {"template": ...}. Per the ticket, without an "attributes" object the engine gives the type no attribute row, so the spec should say "attributes": {} is needed.

## Resolution

### 2026-12-28T22:45:56Z · @conductor

Spec corrected.
