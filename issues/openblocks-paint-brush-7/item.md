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

# openblocks: paint brush wear scenario gives a brush with 24 damage, which the game refuses

`give` says 'Item stack damage 24 was equal to or greater than maximum: 24'. The same brush is used twice instead. Played, passes. Paste: {"name": "each change costs one damage in survival, and the 25th change removes the colour and resets the damage; the plain brush after it changes nothing", "for": ["paint_brush", "canvas"], "level": 3, "covers": ["each change plays the slime sound and costs one damage (Unbreaking respected); at the 25th change (damage above 24) the colour is removed and damage reset: plain again, never gone"], "steps": [{"command": "gamemode survival"}, {"setblock": [0, 0, 0, "openblocks:canvas"]}, {"hold": "openblocks:paint_brush[custom_data={color:255},damage=23]"}, {"use": "openblocks:paint_brush[custom_data={color:255},damage=23]", "on": [0, 0, 0]}, {"wait": 2}, {"ctl": ["inventory"], "expect": "\"damage\": 24"}, {"ctl": ["inventory"], "expect": "color[^0-9]+255"}, {"setblock": [0, 0, 0, "openblocks:canvas"]}, {"use": "openblocks:paint_brush[custom_data={color:255},damage=23]", "on": [0, 0, 0], "keep": true}, {"wait": 2}, {"expect_data": [0, 0, 0, "baseColors[^]]*255(?![0-9])"]}, {"expect_item": ["openblocks:paint_brush", "==1"]}, {"ctl": ["inventory"], "expect": "^(?![\\s\\S]*color[^0-9]+255)(?=[\\s\\S]*durability_left[^0-9]+24\\b)"}, {"hold": "openblocks:paint_brush"}, {"setblock": [0, 0, 0, "openblocks:canvas"]}, {"use": "openblocks:paint_brush", "on": [0, 0, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "baseColors[^]]*16777215"]}, {"command": "gamemode creative"}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

One brush used twice; passes in pa1/pa2.
