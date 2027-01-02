---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: measure the frame rate under thousands of active sky blocks

One status reading right after 40000 blocks were filled said 1.9 fps (27.6 with 4096). Unknown whether it is the filling, the engine's call for each block entity or our hook. The joining alone takes 2.5 ms for 19881 blocks and 7 ms for 20480 with holes, only when the set changes. tmp/fx8_meas.py writes the scenario that compares stone, inactive and active blocks.

## Resolution

### 2026-12-31T09:04:16Z · @conductor

Measured by the lead (run lm1, 140 x 140 blocks, limit 30 fps): stone 30, inactive sky blocks 29.9, active ones 28.8 to 29.4. The reading of 1.9 fps came right after the filling.
