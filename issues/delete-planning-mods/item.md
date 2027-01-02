---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# delete planning/mods/openblocks.contract/zz_machines.json

My trial contract is still there: the token budget's hook refused the command that deletes it. It must not be committed. jj.py and then fix.py in target/fleet/scratch/openblocks-machines write it again.

## Resolution

### 2026-12-30T21:59:30Z · @conductor

zz_machines.json was merged and is gone from the contract folder.
