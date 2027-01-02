---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# contract: 'an item dropped on a hopper with full slots ...' looks at another item

@e[type=item,limit=1] found wheat seeds and kelp of the world (jjm1, jjm5). Last step instead: {"ctl": ["command", "data get entity @e[type=item,sort=nearest,limit=1,distance=..3]"], "expect": "Pos\\W+\\[[^,]+,\\s*\\d*0\\.9\\d", "at": [0, 0, 0]}. Passed in jjm2 and jjm5.

## Resolution

### 2026-12-31T14:25:26Z · @conductor

Read in the contract as it stands today by the lead: it asks for the nearest item. Passed so in jjm2 and jjm5.
