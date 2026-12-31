---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: deferred
priority: normal
epic: thaumcraft-3
---

# horizon: rider steering for a mod's general entity (thaumrust_3 flying carpet)

Needed for: the carpet. Missing: entity_controlling_passenger (native_entity_riding.rs:345) answers only for boats and mobs, and custom entities have no client prediction. Proposed: a declaration that a general type is steered by its first passenger. Workaround: movement_input sent by mod packet, entity moved in general_entity_tick.

## Comments

### 2026-12-27T22:52:47Z · @conductor

Deferred with the Flying Carpet (the person's decision, 2026-12-27). Needed only if the carpet is ported later.
