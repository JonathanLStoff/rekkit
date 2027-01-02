---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: blood-magic-2
---

# contract-check: expect_block on neighbour blocks is not counted, so forge scenarios are rejected as placeholders

soul_armour_forge's socket-emptying scenario and the empty_socket scenario read only neighbour blocks; the checker's placeholder rule accepts only the tested block's state, so a correct negative/positive scenario is rejected. Decide whether neighbour block-state reads count.
