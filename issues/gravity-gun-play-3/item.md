---
created: 2026-12-28
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: gravity-gun-2-2
closed: 2026-12-29
closed_by: conductor
---

# gravity_gun: play the keys, pull, hold and launch kick scenarios of contract_b once the guns exist

make e2e-mod MOD=gravity_gun DRY_RUN=1 stops at the creative tab because gravity_gun:gravity_gun is not an item yet, so these 19 scenarios have been neither validated by the harness nor seen to fail against a wrong expectation.

## Resolution

### 2026-12-29T05:24:37Z · @conductor

All its scenarios have passed in the live game: headless ones in suite ggd, those with clicks, menus or photos in runs ggh1 to ggh7 (build 2b5c4c02951a, 2026-12-28/29).
