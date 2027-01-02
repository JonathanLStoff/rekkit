---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: decide whether the giant zombie's anger is saved

The ticket asks for saved state, but the giant_angry_zombie contract's notes say 'Anger is not saved'. Ours keeps a furious giant furious after a reload, the original calms it. To follow the original, set ANGER's codec to None in zombies.rs and drop its half of the_saved_state_reads_back.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-living.
