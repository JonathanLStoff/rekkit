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

# thaumrust_3: golem work goals must call glue::blocks::marker::around

The level 4 marker scenarios (a golem fills only the container with its colour) need the carry, water and jar goals to use the lookup; nothing calls it yet, so `around` is reported as unused by clippy in the hooks crate.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket ent-golem-clay,ent-golem-stone,ent-golem-wood.
