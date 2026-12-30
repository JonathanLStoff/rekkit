---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: ordering between carriers-registry and blasts_basic-explosive-core (both edit mods/icbm/src/explosive.rs)

fleet-tickets CHECK fails on this one line; the blasts ticket must be ordered after the registry or the reverse

## Resolution

### 2026-12-28T08:14:50Z · @issuectl

The blast core now edits blasts/mod.rs and glue/blast.rs, after carriers-registry.
