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

# contract pointer: "sneaking right click in air, within 10 blocks of the eye, stores a can"

`z...8` is the plot's number, the stack keeps the world's position. What it expects is unchanged. Paste: {"name": "sneaking right click in air, within 10 blocks of the eye, stores a cannon: 'Selected cannon for targeting' and its point on the stack", "for": ["pointer"], "level": 3, "area": [4, 12], "covers": ["sneaking right click on air ray-casts 10 blocks from the eye; on an IPointable tile it stores lastPoint (x, y, z, dimension) and calls onPointingStart"], "steps": [{"setblock": [0, 1, 8, "openblocks:cannon"]}, {"hold": "openblocks:pointer"}, {"key": "shift", "action": "down"}, {"wait": 5}, {"use_item": true}, {"wait": 5}, {"key": "shift", "action": "up"}, {"wait": 5}, {"expect_message": "Selected cannon for targeting"}, {"ctl": ["inventory"], "expect": "lastPoint(?=.*x:-?\\d+)(?=.*y:\\d+)(?=.*z:-?\\d+)(?=.*minecraft:overworld)"}]}

## Resolution

### 2026-12-30T22:03:41Z · @conductor

The corrected steps are in the pointer contract word for word.
