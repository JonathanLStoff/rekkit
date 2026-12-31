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

# thaumrust_3: check that no glue asks for the key of an item or block that has no JSON

The engine refuses unknown item and block keys when it prepares the parts, and unit tests and clippy do not show it. Warding had this fault for blocks. contract-check still lists as not in the port: portable_hole, wand_of_equal_trade, wand_of_excavation, goggles_of_revealing, boots_of_the_traveller, warded_jar, brain_in_a_jar and the thaumium tools and armour. I did not check whether other glue calls item_key or block_key for them. A check in make check-mods would catch it.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-unit-tests.
