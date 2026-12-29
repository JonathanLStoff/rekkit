---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# harness: add the {"relog": true} scenario step

scripts/e2e_harness.py rejects it as an unknown step and planning/harness.md does not list it, so gravity_gun's dry run fails and its three logout scenarios cannot play. Rerun make e2e-mod MOD=gravity_gun DRY_RUN=1 once it is in.
