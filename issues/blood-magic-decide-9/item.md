---
created: 2026-12-29
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: blood-magic-2
closed: 2026-12-30
---

# blood_rust: decide the Teleport and Watery Grave owner check

All eight uses do nothing for a bound player in the original, yet the spell table charges LP and plays the fizz. The outline's four effect attributes contradict that. Either reword them to 'no effect, LP charged' or decide to fix the bug in the port; the scenarios now expect the original. Lightning Bolt ranged and melee are dead the same way.

## Resolution

### 2026-12-30T07:22:42Z · @issuectl

Decided: the casts fire (the original's inverted owner check is a bug); the LP charge stays. Recorded in planning/classic-bug-policy.md section 26.
