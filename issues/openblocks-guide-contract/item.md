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

# openblocks guide contract: the cap scenario clicks the minus button

guide.json gives the north face as x = u; it is x = 1-u (BlockGuide 133-142 with BlockRotationMode NONE, which mirrors U on north and east). At yaw -5.95 PosY went 3 to 2 in gd3. What it expects does not change; the same steps with yaw 5.95 passed in gd3. Paste: {"name": "with guide.maxHalfAxis at 3 a mouse click on the increment button at PosY 3 leaves it at 3", "level": 3, "covers": ["six half-axis sizes (negX, negY, negZ, posX, posY, posZ) default 8 each, stored and dropped; each runs 0 .. guide.maxHalfAxis (default 64)"], "steps": [{"setblock": [0, 1, 0, "openblocks:guide[facing=up,turn=0]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {PosY:3}"], "at": [0, 1, 0]}, {"settings": {"guide.maxHalfAxis": 3}}, {"wait": 5}, {"look": [5.95, -8.44]}, {"ctl": ["mouse", "right", "click"]}, {"wait": 5}, {"expect_data": [0, 1, 0, "PosY\\W+3(?![0-9])"]}, {"settings": {"guide.maxHalfAxis": 64}}]}

## Resolution

### 2026-12-30T13:29:27Z · @conductor

Yaw 5.95 pasted; passes in gu4.
