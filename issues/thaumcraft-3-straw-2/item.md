---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: straw golem did not harvest in two played scenarios

ONLY=straw_golem: 'harvests ripe wheat, carrots and potatoes once each ... [b]' found 0 of 3 expected blocks, and 'killed after a harvest ... [b]' 0 of 1 after 1000 ticks. Cause not looked into. The golems' speed is written now where it was not before, so that may play a part.

## Resolution

### 2026-12-28T21:37:14Z · @conductor

In tc3-golem-faces / tc3-review-golemlook; the straw golem's tests were corrected and pass.
