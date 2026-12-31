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

# thaumrust_3: capacitor glue: vis on the item

The loot table copies block entity storedVis to custom_data.amount. The glue (hooks/src/glue/blocks/crystal_capacitor.rs, still empty) must save storedVis under that name, leave it out at 0 (else an empty one drops with amount 0 and does not stack with new ones), read amount on placing, show 'Holds N vis', and not push a second drop.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of the ticket be1-capacitor.
