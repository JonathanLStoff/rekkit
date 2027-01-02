---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
---

# openblocks: two older scenarios fail on both builds

'sneaking in the glider dives with the sneak numbers' (hangglider; 3 of 3 alone on each build, too few ticks between its two readings) and 'in another dimension it waits with its map' (cartographer). Found while replaying; not looked into further

## Comments

### 2027-01-01T01:55:49Z · @lead

Both were scenario faults: glider waits were sped up for the world but not for the player (real_time now), and clicks are ignored for about 60 ticks after a change of dimension (waits 200 now). 8 of 8 and 5 of 5 plays pass.
