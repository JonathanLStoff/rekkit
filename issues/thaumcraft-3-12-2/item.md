---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: 12 Repair scenarios still expect gear in the pack to mend

EventHandler:224-240 mends only the hotbar and the armour, and the code now does so. These put gear in inventory.0/inventory.1 (Slot 9b/10b) and expect it to mend. Scenario indexes from 0, all in planning/mods/thaumrust_3.contract: gear.json 0, 1, 2; boots_of_the_traveller.json 6; goggles_of_revealing.json 6; thaumaturges_boots.json 3; thaumaturges_leggings.json 3; thaumaturges_robe.json 3; thaumium_boots.json 2; thaumium_chestplate.json 2; thaumium_helmet.json 2; thaumium_leggings.json 2. Likely fix: put the carried gear in free hotbar slots and read those slots. gear.json 2 fills all 9 hotbar slots and 10 pack slots: split it into runs of 9, or expect the pack ones unchanged. Then play them. For the test-smith; owns: those 10 files.

## Resolution

### 2026-12-29T07:59:17Z · @conductor

Done by the conductor.
