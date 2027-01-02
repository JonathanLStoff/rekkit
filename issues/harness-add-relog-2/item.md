---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# harness: add the {"relog": true} scenario step, then dry-run and play gravity_gun's three logout scenarios

make e2e-mod MOD=gravity_gun DRY_RUN=1 fails on 'unknown step {"relog": true}'. The conductor's resolution says this step is already in progress; skip if a ticket exists.
