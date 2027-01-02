---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# conductor: crane's smoother (EntitySmoothMove) ticket, so the eye can use it instead of its own copy in src/eye/flight.rs

groups.md lists crane as the eye's dependency; crane.json has no smoother ticket yet, so the eye duplicates the numbers

## Resolution

### 2026-12-29T23:09:30Z · @issuectl

Done: eye-flight is after crane-smooth-move and uses it.
