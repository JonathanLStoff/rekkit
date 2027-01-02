---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# outline: the golden eye entity's features entry reuses id golden_eye, the item's id

planning/mods/openblocks.features.json has two entries with id golden_eye (the item at line 1069, the entity at line 1437). The entity's own id is EntityGoldenEye (registered as the flying entity, file golden_eye_entity.json); the outline should name it golden_eye_entity so the two do not merge when issues are made.

## Resolution

### 2026-12-30T02:19:57Z · @conductor

The entity's entry is golden_eye_entity now, in the outline and its group file.
