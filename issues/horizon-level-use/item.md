---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: level.use_item_on_block cannot place a block

Its stand-in is put 1.5 blocks out from the clicked face, so its body fills the cell the block should go to and the use is refused without a reason (native_level_use_item.rs). Not needed any more here: /dev/null uses a fake player of its own with perform_action_scoped.
