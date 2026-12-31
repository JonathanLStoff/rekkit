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

# thaumrust_3: golem action animation (startActionTimer) is not shown

AIHarvestCrop#c ends with EntityGolemBase#startActionTimer:479-484 (action = 8 and entity event 4 to the clients), which moves the golem's arms. Our golem files have no action timer, so the straw golem harvests without the movement. It belongs in the shared body and the golem renderer, with harvest.rs calling it after a harvest.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-golem-loose.
