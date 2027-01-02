---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: an item's drawing is not told which player holds it

ItemModelOwner has a position and is_local_player, which is false for one's own player in third person. The hang glider matches the holder by place within 1.5 blocks, which is wrong for two players side by side.
