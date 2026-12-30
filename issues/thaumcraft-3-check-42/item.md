---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: check the other glue/blocks ticks and level attachments for levels split into regions

lib.rs level_tick_post also calls about 15 other blocks::*::tick functions once per region (alembic, arcane_ear, brain_jar, crucible, infernal_furnace, warding, magic_mirror and others); they were not read here. A region's level attachments are empty and never saved, so anything they keep with Holder::Level is lost or split there.

## Resolution

### 2026-12-28T23:29:10Z · @conductor

In tc3-queues, tc3-odd-ends, tc3-tab-order or tc3-review-rest (2026-12-28), or already done.
