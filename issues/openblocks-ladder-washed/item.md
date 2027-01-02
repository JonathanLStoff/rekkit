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

# openblocks: a rope ladder washed away by water sometimes leaves no item

## Description

## Comments

### 2026-12-31T22:26:48Z · @conductor

'water washes a rope ladder away and it drops' fails in 2 of about 9 plays on native-050b304-f5bdc8a4b5c3 (ms3, ladb2), always with several games running: no item within 6 blocks 8 to 12 ticks after the water, none in the plot 45 ticks later. Passed on every earlier build it was played on. Find out: is the item never made (hooks/src/simple/ropeladder.rs neighbor_changed_v2 removes the block without a drop when it runs before the water's own break; the drop then rests on later::note), taken by the player, or carried off by the water.

### 2026-12-31T22:28:30Z · @conductor

Nine more plays with three games running: 1 failed (ladb2). In all 2 failures in 12 plays on this build. In lada1 and ladc2 the item was there at first and gone 45 ticks later.

### 2027-01-01T01:10:03Z · @domain-builder-pro

[domain-builder-pro] done: The mod loses nothing: water carries the item out of the 6 blocks the scenario searches, or the player picks it up. The scenario is mended (walls two high); the mod is unchanged.
Files: planning/mods/openblocks.contract/zz_look.json
TEST: 120 washes on native-050b304-f5bdc8a4b5c3 (trace_lkw2), item looked for in the whole world and in the inventory: with walls two high 50 of 50 items lie in the pit; with the old walls (one high) 70 of 70 exist, 6 of them more than 6 blocks from the player, 7 washes with an item picked up, 4 of those with nothing lying anywhere. An earlier 40 (trace_lkw1): 1 with nothing lying, inventory not looked at. "lk fix water washes a rope ladder away and it drops" passes on the old build (lkold3) and 3 times on native-050b304-06f840b99642 (lkn2, lkn3, lkn4). neighbor_changed_v2 and later are not involved. The bad trace ladb2 itself does not say where its item went; out of range is the likely reason. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2027-01-01T01:10:03Z · @conductor

The mod loses nothing: water carries the item out of the 6 blocks the scenario searches, or the player picks it up. The scenario is mended (walls two high); the mod is unchanged.
