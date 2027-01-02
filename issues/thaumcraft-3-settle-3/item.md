---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: settle the burn time of greatwood and silverwood logs (400 / none, or 300 for both)

The outline takes 400 and 'is not fuel' from Thaumcraft#getBurnTime:114-120, but BlockMagicalLog:13 gives the block the wood material. From memory, Minecraft 1.4.7's TileEntityFurnace#getItemBurnTime returns 300 for any wooden block item before it asks mod fuel handlers, so in play both logs would burn 300 ticks. That class is not in assets/decompiled, so I could not confirm it. The scenarios use the outline's numbers for now; if 300 is right, both the outline and the two fuel scenarios change.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
