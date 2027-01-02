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

# contract: scenarios for the hopper's valves and its portal sparks

contract-check misses one for 'model draws body and valves per side set (valve: items, XP or both)' and one for 'client portal particle each tick while enabled'. NEW ones that passed: 'jj drawn both blocks in the world and in slots' (jjd2) and 'jj drawn the hopper lets portal sparks fly only while it is on' (jjd5); jj.py in target/fleet/scratch/openblocks-machines writes them. Put those statements into their 'covers'. The sparks one only checks that the pictures differ.

## Resolution

### 2026-12-30T21:59:29Z · @conductor

Scenarios for valves and item look are in vacuumhopper.json; passed in jl3 and jl4 (commit 7c26c0e0d).
