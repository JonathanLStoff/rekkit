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

# thaumrust_3: 12 Repair scenarios expect gear in the pack to mend; move it to the hotbar

EventHandler#livingTick:222-240 mends only the hotbar and the armour, and the port now does too. These put the carried piece in inventory.0 (Slot 9b) and expect it to mend, so they will fail. gear.json: 'a worn robe with Repair I and a carried pickaxe with Repair II...', 'a node with 5 vis mends about 5 points...', 'gear: all 19 kinds with Repair I mend in the hotbar and the inventory...' (this one needs its pack pieces played in hotbar batches, or expected to stay at 100, and its vis total and name changed). One 'worn with Repair I ... carried with Repair II ...' scenario each in boots_of_the_traveller, goggles_of_revealing, thaumaturges_robe, thaumaturges_leggings, thaumaturges_boots, thaumium_helmet, thaumium_chestplate, thaumium_leggings, thaumium_boots. Fix for all but the 19 kinds: put the carried piece in a free hotbar slot and read that Slot. The files are not in tc3-late-items' owns.

## Resolution

### 2026-12-29T07:39:01Z · @conductor

Tests moved to the hotbar; to be played on the next build.
