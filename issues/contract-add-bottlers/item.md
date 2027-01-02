---
created: 2026-12-30
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# contract: add the bottler's trials for sided access and conservation

NEW scenarios, passed: game hopper above, game hopper below, dropper (jjm2), ten bottles across a chunk reload (jjm2, jjm5), empty bottler after a reload (jjm4). Their text: run 'py -3 target/fleet/scratch/openblocks-machines/jj.py' and take the scenarios of those names from planning/mods/openblocks.contract/zz_machines.json, then delete that file. 'covers' is still empty in them.

## Resolution

### 2026-12-30T21:59:29Z · @conductor

The bottler's trials for sided access and automation are in xpbottler.json and passed in jl1 (commit 7c26c0e0d).
