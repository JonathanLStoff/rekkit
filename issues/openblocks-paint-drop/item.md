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

# openblocks: paint can drop scenario expects another print order

`data get` writes components before id. Only the pattern changes. Played, passes. Paste: {"name": "paint can drops the item with its colour and amount when broken [b]", "for": ["paintcan"], "level": 3, "covers": ["colour and amount are kept on the item (one id, colour and amount as item components); the placed block drops that item"], "steps": [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, "openblocks:paintcan[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {color:255,amount:20}"], "at": [0, 0, 0]}, {"break": [0, 0, 0]}, {"wait": 5}, {"ctl": ["command", "data get entity @e[type=item,limit=1,distance=..3] Item"], "expect": "^(?=[\\s\\S]*openblocks:paintcan(?![a-z_]))(?=[\\s\\S]*color[^0-9]+255(?![0-9]))(?=[\\s\\S]*amount[^0-9]+20(?![0-9]))"}, {"command": "gamemode creative"}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Pattern pasted; passes in pa1/pa2.
