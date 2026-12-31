---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# openblocks: paint slot scenario uses an insert with item components, so the dry run fails

make e2e-mod MOD=openblocks DRY_RUN=1 stops with: scenario 'paint slot takes a full can or milk, refuses a half can; dye slot takes cyan dye': bad step {insert: [0,0,0,'openblocks:paintcan[custom_data={color:255,amount:30}]',1]}; insert takes a plain item id, components go through ctl item replace. The step is in another writer's contract file, which this ticket does not own.

## Resolution

### 2026-12-30T01:59:50Z · @conductor

Corrected in afe56bc4: check_steps.py, which runs the harness's own step code, names no bad step in the paint files.
