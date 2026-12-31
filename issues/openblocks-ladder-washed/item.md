---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: openblocks-4-check
---

# openblocks: a rope ladder washed away by water sometimes leaves no item

## Description

## Comments

### 2026-12-31T22:26:48Z · @conductor

'water washes a rope ladder away and it drops' fails in 2 of about 9 plays on native-050b304-f5bdc8a4b5c3 (ms3, ladb2), always with several games running: no item within 6 blocks 8 to 12 ticks after the water, none in the plot 45 ticks later. Passed on every earlier build it was played on. Find out: is the item never made (hooks/src/simple/ropeladder.rs neighbor_changed_v2 removes the block without a drop when it runs before the water's own break; the drop then rests on later::note), taken by the player, or carried off by the water.

### 2026-12-31T22:28:30Z · @conductor

Nine more plays with three games running: 1 failed (ladb2). In all 2 failures in 12 plays on this build. In lada1 and ladc2 the item was there at first and gone 45 ticks later.
