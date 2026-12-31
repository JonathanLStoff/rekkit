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

# openblocks tank contract: three scenarios with wrong steps

'16 xp buckets' and 'empty hand drains' pour 15 buckets, not 17 and 16; the two xp queries save a digit of the player's name. Expectations unchanged; all of these passed in the game as given here. Paste: [{"name":"16 xp buckets fill a tank to 16000 mB and a 17th cannot pass it","level":3,"covers":["holds 16000 mB of one fluid (16 buckets); accepts only its own fluid or empty","right-click with a held xp bucket fills it; a full tank still uses the click and keeps the bucket"],"steps":[{"setblock":[0,0,0,"openblocks:tank"]},{"hold":"openblocks:filledbucket"},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"wait":2},{"expect_data":[0,0,0,"Amount[^0-9-]+16000(?![0-9])"]},{"ctl":["inventory"],"expect":"filledbucket"}]},{"name":"empty hand drains 140 mB into 7 points: the next level from 0, 20 mB per point","level":3,"covers":["right-click with an empty hand gives the player xp juice as points, up to the next level, 20 mB per point"],"steps":[{"setblock":[0,0,0,"openblocks:tank"]},{"hold":"openblocks:filledbucket"},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"use":"openblocks:filledbucket","on":[0,0,0]},{"command":"clear @s"},{"command":"xp set @s 0 levels"},{"command":"xp set @s 0 points"},{"interact":[0,0,0]},{"wait":2},{"expect_data":[0,0,0,"Amount[^0-9-]+15860(?![0-9])"]},{"command":"xp query @s levels","save":{"name":"lvl","regex":"has (\\d+)"}},{"expect_value":"$lvl == 1"}]},{"name":"empty hand on a tank with 19 mB gives no xp [b]","level":3,"covers":["right-click with an empty hand gives the player xp juice as points, up to the next level, 20 mB per point"],"steps":[{"setblock":[0,0,0,"openblocks:tank"]},{"ctl":["command","data merge block {x} {y} {z} {tank:{FluidName:xpjuice,Amount:19,Capacity:16000}}"],"at":[0,0,0]},{"reload_chunk":true},{"wait":5},{"command":"clear @s"},{"command":"xp set @s 0 levels"},{"command":"xp set @s 0 points"},{"data":[0,0,0,"tank.Amount"],"save":"a0"},{"interact":[0,0,0]},{"wait":5},{"data":[0,0,0,"tank.Amount"],"save":"a1"},{"expect_value":"$a1 == $a0"},{"command":"xp query @s levels","save":{"name":"l1","regex":"has (\\d+)"}},{"expect_value":"$l1 == 0"}]}]

## Resolution

### 2026-12-30T22:03:40Z · @conductor

The three corrected scenarios are in tank.json; last played without a failure in xq1 and xq2.
