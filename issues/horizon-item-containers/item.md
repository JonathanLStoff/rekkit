---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: item_container's nested extract takes nothing for a creative player's hand

ItemPlace::Nested in PlayerHand reports one taken, but the hand keeps its old contents, because a creative hand gives without losing. I edit the component instead.
