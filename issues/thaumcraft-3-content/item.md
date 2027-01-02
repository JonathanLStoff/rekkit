---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 content: menu file for the hungry chest

content/data/thaumrust_3/horizon/menu/hungry_chest.json does not exist (there is no menu folder). The glue names the menu thaumrust_3:hungry_chest; without the file the chest is not expected to open. It needs "slots": 27 and no data slots (check whether data_slots may be 0 or left out).

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of tc3-content-loose-ends.
