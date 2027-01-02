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

# thaumrust_3: the golem in its screen must hold a fixed pose, not follow the pointer

Low. Owner: hook-engineer (spec-writer for the spec line). hooks/src/glue/blocks/golem_screens.rs and golem_screens_advanced.rs, Panel::golem use GuiEntityLook::At(cursor). Java drawGolem gets the pointer but never uses it: the golem is turned 210 about y with head yaw 20 and pitch 3 (GuiGolemClay:106-109, the same in the other screens read). A wood golem without the intelligence core hangs its head: yaw -10, pitch 30 (GuiGolemWood:70-78). The spec's 'looking at the pointer' is wrong.

## Resolution

### 2026-12-28T21:41:47Z · @conductor

In tc3-golem-looks.
