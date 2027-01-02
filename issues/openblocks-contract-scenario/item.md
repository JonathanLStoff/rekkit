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

# openblocks contract: a scenario for the tank's light

Nothing in the contract checks it, and it was broken for the player while the server had it right. Paste: {"name": "light beside a tank of xp juice is 9 and beside an empty one 0 [b]", "level": 3, "covers": [], "for": ["tank"], "steps": [{"command": "time set midnight"}, {"setblock": [0, 0, 0, "openblocks:tank"]}, {"wait": 10}, {"ctl": ["light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}"], "at": [1, 0, 0], "expect": "(?s)block\\W+(\\w+\\W+)?0(?![0-9])"}, {"ctl": ["command", "data merge block {x} {y} {z} {tank:{FluidName:\"xpjuice\",Amount:1000}}"], "at": [0, 0, 0]}, {"wait": 60}, {"ctl": ["light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}"], "at": [0, 0, 0]}, {"ctl": ["light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}"], "at": [0, 1, 0]}, {"wait": 60}, {"ctl": ["light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}"], "at": [1, 0, 0], "expect": "(?s)block\\W+(\\w+\\W+)?9(?![0-9])"}, {"command": "time set noon"}]}

## Resolution

### 2026-12-30T08:09:32Z · @conductor

Light scenario added to tank.json; passes.
