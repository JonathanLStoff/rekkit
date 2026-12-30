---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: camouflage copy leaves 0 stone; Java keeps the stack (BYinXing onMachineActivated returns true, stack not used up)

camouflage.rs use_item_on returns Success without touching the stack, so the likely cause is a None return (e.g. native_with_mod_block_entity?) that hands the click to vanilla BlockItem placement. Not changed: no proof. Check in game whether stone was placed at [2,1,1].
