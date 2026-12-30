---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-3-2
---

# horizon: menu_quick_move cannot empty the clicked slot

The hook's stack is a &mut ItemStack whose count cannot be 0 (set_count(0) is refused), and when the hook is handled the engine writes that stack back to the clicked slot (settle in horizon-client native_quick_move.rs), over anything the mod wrote there. A mod that moves a whole stack therefore leaves at least one item behind, a duplicate. The hook needs an Option<ItemStack> or a way to say the slot is empty. The soul forge works around it by moving on its next tick.
