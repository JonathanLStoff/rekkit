---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod spec, flail 'Gone when the owner holds something else' lacks the rule

The ball's own tick compares the KIND of item, not the stack: another flail of the same kind in the hand keeps the ball.
