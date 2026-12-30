---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: nether-ores-8
labels:
- mod:rusty_nether_ores
- role:hook-engineer
- step:8
- ticket
- key:nether-ores-speed
closed: 2026-12-27
closed_by: conductor
---

# rusty_nether_ores: Hellfish are 1.75 times too fast

## Description

Found by the live run: a freed hellfish is more than 2.5 blocks away after about 10 ticks. 1.7.10's old AI moves at 0.1 times the attribute, Horizon at its square, so 0.925 to 1.025 becomes sqrt(0.1 * old) = 0.304 to 0.320, not 0.39 to 0.43. Spec Q6 is corrected.

## Resolution

### 2026-12-28T03:55:22Z · @conductor

Speed 0.312; measured in game at 1.52 times a silverfish, as in the original.
