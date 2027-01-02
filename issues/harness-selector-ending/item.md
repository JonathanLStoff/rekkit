---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: soul-shards-8
---

# harness: a selector ending in limit=1 gets a second distance and sort

A valid scenario selector '@e[...,distance=..0.9,sort=nearest,limit=1]' reached the game with x,y,z,distance=..32,sort=nearest added and failed with "Option 'distance' isn't applicable here" (latest.log of part_s1_1). The harness should leave a selector that already has distance or sort alone, or the lint should flag it. The added x,y,z may also move the dx/dy/dz boxes of the cage_mark selectors with limit=1; not verified.
