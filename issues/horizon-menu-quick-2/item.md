---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: menu_quick_move for blockless mod menus

The hook runs only for a block entity's menu (native_quick_move.rs:135, Slots::Block). A menu opened without a block (golems, hand mirror) cannot route its own shift-click or tell one from a normal click, which the two differences below need.
