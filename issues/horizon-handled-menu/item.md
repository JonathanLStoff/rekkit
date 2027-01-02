---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: a handled menu_quick_move cannot empty the clicked slot

ItemStack refuses count 0 (item_stack.rs:386) and settle (native_quick_move.rs:76) writes the unchanged stack back, so a mod that moved everything would double the items. Read from the source, not tried in play. The design moves the items in the next block entity tick instead.
