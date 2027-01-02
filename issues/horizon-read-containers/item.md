---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: ccsensors-3-code
---

# horizon: read containers and entities of a level not in place, for ccrustsensors

Needed for: spec 2.4 and 8 (a channel crosses dimensions). Missing: container_size, container_stack, level_entities_in and level_all_entities answer None for a parked level, so a sensor in another dimension than its controller finds no vanilla containers and no entities, and its WorldProbe leaves out AnimalCount and MobCount. Proposed hook: the same host methods answering for a parked level, read only. Workaround: none; the reading is empty, `no results`, or lacks those two keys.
