---
created: 2027-01-02
updated: 2027-01-02
type: bug
status: open
priority: normal
epic: thermal-foundation
labels:
- mod:thermal_foundation
- ticket
- role:content-author
- step:4
---

# thermal_foundation: basalz and blitz drop another dust than their contract says

## Description

Seen in game 2027-01-02. loot_table/entities/basalz.json drops obsidian dust and blitz.json drops saltpeter; their contracts expect basalz dust and blitz dust (both are in rekkit_materials). The 'health and melee numbers' tests of basalz, blitz and blizz also fail: the reply is 'No entity was found'. Settle the drops from the original, then make the loot tables or the contracts say so.

Acceptance: the basalz, blitz and blizz scenarios pass in a game with rekkit_materials.
