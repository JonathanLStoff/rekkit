---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3 markers contract A: check the home chest is empty after the marker is removed in the earlier marker files

In cyan_marker.json and purple_marker.json (the other earlier markers were not read) the second half only checks that no more cobblestone arrives, so it also passes if the golem has died or stopped. AITakeHomeInv#a:19-75 takes from home without needing a target, so expect_container [4,0,2,cobblestone,==0] after the second wait closes the gap.

## Resolution

### 2026-12-28T21:15:48Z · @conductor

Question goes to the review tc3-review-living.
