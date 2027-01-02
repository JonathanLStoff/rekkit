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

# thaumrust_3: hoe_of_growth mines at speed 10 and may wear from hits and mined blocks

hoe_of_growth.json has a minecraft:mineable/hoe rule at speed 10 and does not set damage_per_block or minecraft:weapon, so it keeps the defaults. The thaumium_hoe contract says the 1.4.7 ItemHoe takes no wear from a hit or a mined block. Check ItemElementalHoe against the Java; if it is the same, use thaumium_hoe.json's tool and weapon components.

## Resolution

### 2026-12-28T14:51:53Z · @conductor

In the ticket it-tool-hoe.
