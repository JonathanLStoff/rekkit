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

# sky scenario 'inverted sky in hand shows the Inverted tooltip [b]' cannot pass

`ctl inventory` answers no tooltip. The steps below hover the item in a double chest (the cursor rests on the middle of the window) and compare with a plain one; they passed in run decg3. They change how the check is made, not what is expected. Paste: [{"setblock": [0, 0, 1, "minecraft:chest[facing=north,type=left]"]}, {"setblock": [1, 0, 1, "minecraft:chest[facing=north,type=right]"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.22 with openblocks:sky"], "at": [0, 0, 1]}, {"ctl": ["command", "item replace block {x} {y} {z} container.22 with openblocks:sky"], "at": [1, 0, 1]}, {"interact": [0, 0, 1]}, {"wait": 15}, {"photo": "xx_tip_plain"}, {"ctl": ["close"]}, {"ctl": ["command", "item replace block {x} {y} {z} container.22 with openblocks:sky[custom_data={inverted:1}]"], "at": [0, 0, 1]}, {"ctl": ["command", "item replace block {x} {y} {z} container.22 with openblocks:sky[custom_data={inverted:1}]"], "at": [1, 0, 1]}, {"interact": [0, 0, 1]}, {"wait": 15}, {"expect_photo": {"name": "xx_tip_inverted", "diff_from": "xx_tip_plain", "region": [0.3, 0.2, 0.8, 0.8], "min_changed": 100}}, {"ctl": ["close"]}]

## Resolution

### 2026-12-30T09:25:26Z · @conductor

Tooltip checked by a picture of the hovered item; passes (da2).
