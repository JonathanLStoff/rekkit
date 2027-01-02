---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: low
epic: thaumcraft-3
labels:
- horizon
- mod:thaumrust_3
---

# horizon: a menu without a block marks chunk (-134217728, 0) dirty and warns

# horizon: a menu without a block marks chunk (-134217728, 0) dirty and warns

A container screen that has no block position uses the key `(i32::MIN, 0, 0)` (`game/network/remote/menus.rs:832`, `book_screen/open.rs:304`); a change in it calls `mark_dirty`, which logs "No data for position: chunk (-134217728, 0)" (`horizon-client-render/src/world.rs:1376`). One WARN per change in a mod's menu; nothing is lost.
