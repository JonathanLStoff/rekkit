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

# thaumrust_3: node_placement contract expects totems in the Nether, where the original makes almost none

Scenario 'totems of 1 to 4 on an obsidian tile in new Nether chunks (4)' needs $tiles >= 1 in the Nether. ThaumcraftWorldGenerator:81 starts at getFirstUncoveredY - 1, one block under the cave floor, so the air check at :99 meets the floor itself and :103 fails; only an open space reaching down to y 5 gets a totem. The spec's correction of 2026-12-27 says the same. The test-smith should look for totems in the overworld instead (hilltop stones also use tiles and totems there), and correct the contract note that says totems are counted in the Nether, and air_above_ground 2 (it is 1).

## Resolution

### 2026-12-28T21:15:17Z · @conductor

Settled: contract-check, check-mods COMPLETE=1 and the gate (now with the hooks crate) pass; the check or the contract named here was corrected.
