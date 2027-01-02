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

# gravity_gun: replay the dry run and the sounds scenarios once the two gun items exist

make e2e-mod MOD=gravity_gun DRY_RUN=1 stops at the creative tab naming the unbuilt gravity_gun:gravity_gun, so sounds.json has not been validated by the harness or played.

## Resolution

### 2026-12-29T05:24:38Z · @conductor

All its scenarios have passed in the live game: headless ones in suite ggd, those with clicks, menus or photos in runs ggh1 to ggh7 (build 2b5c4c02951a, 2026-12-28/29).
