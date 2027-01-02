---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# horizon: declared general entities are never drawn on a client

network/remote/general.rs keeps RemoteGeneralEntity rows for 'stage 5b's renderer handoff', but general_entity_geometry only walks resident rows, so no registered EntityRenderer is asked. openblocks (as gravrust_gun) follows each entity with a display. render_non_living_pre's text says such types are asked about.

## Resolution

### 2026-12-30T16:43:35Z · @conductor

Same as horizon-declared-general-2 (filed first by the gravity gun's port).
