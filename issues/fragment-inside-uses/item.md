---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# fragment: inside() uses the full cell box, not the block's collision shape

block_states().collision(state) exposes the shape (horizon-mod-vocab block/block_states.rs:487); a stuck fragment on a slab or fence is judged by the whole cell. shortcut comment is in glue/fragment.rs.
