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

# vacuum hopper: explain the drop count when a player breaks a full one

NOT cleared up. In jjm2 the harness's reply to the break counted 956 cobblestone for a hopper that held 640, and the player's inventory got 51 in the time the scenario gave. Through setblock destroy 576 items came back as exactly 576 (jjm3). The harness may count merging item entities twice, but I did not verify that: compare with a full chest broken the same way (scenario 'jj control' in target/fleet/scratch/openblocks-machines/jj.py, played in jjm3, its reply not read) and count what lies in the world.

## Resolution

### 2026-12-30T21:59:30Z · @conductor

No loss: the harness counts merging stacks twice. A plain chest shows the same; ground plus picked up is 640 of 640. The corrected scenario passed in jl1.
