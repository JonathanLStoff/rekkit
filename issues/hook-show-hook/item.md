---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: soul-shards-3-2
closed: 2026-12-28
closed_by: conductor
---

# hook-show and hook-find miss Registrar methods and block_entity_client_tick

block_entity_part, block_entity_type_key and block_entity_client_tick exist and compile, but the tools say no hook or host method has that name, so an agent cannot look them up.

## Resolution

### 2026-12-28T18:59:28Z · @conductor

Fixed on chore/port-tooling (b68382a4).
