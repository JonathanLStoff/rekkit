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

# thaumrust_3 spec: a golden hoe gives Tool 1, not 2; vi and uo are shears and hoe

'Bonus aspects of gear' says Tool 2 up to stone or gold. ThaumcraftCraftingManager:505-508 tests wood's 59 uses first, and gold has 32, so gold gets 1; the code follows the Java. The 'unconfirmed' remark can go for uo (ItemElementalHoe extends uo); vi as shears is inferred from the order of the obfuscated names.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-things.
