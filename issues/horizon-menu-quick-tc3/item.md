---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: menu_quick_move cannot empty the clicked slot

After Flow::Cancel, native_quick_move.rs settle writes event.stack back over the slot, and mod_api's ItemStack cannot have a count of 0. The hook's stack should be an Option, or a zero count allowed. The worktable works around it by moving the stack one tick later.
