---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun: contracts of both guns have no level-2 scenarios

contract-check reports 10 attributes without a covering level-2 (item use) scenario in each of planning/mods/gravity_gun.contract/gravity_gun.json and supercharged_gravity_gun.json. It labels them content-author, but contract scenarios are the test-smith's, so a content-author cannot clear them.

## Resolution

### 2026-12-28T17:30:12Z · @conductor

Solved: the merged contracts cover every attribute; contract-check OWNER=test-smith is clean.
