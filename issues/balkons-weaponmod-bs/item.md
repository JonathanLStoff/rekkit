---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod: B's thrown-entity contracts stand the player on a block's edge

contract_b's knife.json has 13 'tp' steps to z -1.5, which contract_check reports as a block's edge because the harness adds 0.5 itself; spear, javelin and cannon_ball have x.5 steps too (11, 11 and 14, not checked one by one).
