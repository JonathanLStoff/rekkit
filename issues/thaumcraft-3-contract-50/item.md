---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: contract-check refuses the model of the infernal furnace's heart

make contract-check: 'thaumrust_3:block/infernal_furnace: a vanilla or unknown model; give the block its own model' (owner content-author). The contract itself says the heart is drawn as a full cube of minecraft:block/lava_still (BlockArcaneFurnaceRenderer:15-26), so either the model file or the check needs a change. Not a file of this ticket.

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
