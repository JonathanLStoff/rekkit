---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract explosive, last_stand, flim_flam: enchant scenarios that cannot pass as written

A loot function's key is `type` and no longer `function`, and the client's inventory is a few ticks late after /enchant and item modify. ONE CHANGES WHAT IT EXPECTS: Explosive's costs, now nothing at power 105 instead of level 3, because of the linear costs. All pass. The budget stopped me before I could put the JSON here. Paste: the "s" objects of target/fleet/scratch/openblocks-sleeping-bag-4/paste2.json whose "old" name contains 'goes on a' or 'enchanting costs' ("file" names the contract, "old" the scenario it replaces).

## Resolution

### 2026-12-30T19:20:29Z · @conductor

Pasted; passed in ks1. The one changed expectation (no level 3 at power 105) is the engine's linear cost, ticket horizon-enchantment-costs; a table never reaches 100.
