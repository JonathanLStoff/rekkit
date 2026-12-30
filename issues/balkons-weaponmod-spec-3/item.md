---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec: pellet damage counts to the target's own position, and a bolt's 16 or 20 varies with spread

'Blunderbuss shot entity' (342-349): the distance is from the firing spot to the target's foot position, not the blocks the pellet flew. 'Crossbow bolt entity' (350-356): spread changes the speed a little, so 16 can be 17 by hand and a dispenser's 20 can be 19 to 22.
