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

# openblocks: plain paint brush scenario reads a damage of 0 the reply leaves out

An undamaged item has durability_left 24 and no damage. Played, passes. Paste: {"name": "plain brush does nothing on a canvas and keeps no damage; a coloured brush paints it", "for": ["paint_brush", "canvas"], "level": 3, "covers": ["plain brush (no colour) does nothing on use but takes the click; a coloured brush (one id, colour as component) paints"], "steps": [{"setblock": [0, 0, 0, "openblocks:canvas"]}, {"hold": "openblocks:paint_brush"}, {"use": "openblocks:paint_brush", "on": [0, 0, 0]}, {"wait": 2}, {"ctl": ["inventory"], "expect": "durability_left[^0-9]+24\\b"}, {"expect_data": [0, 0, 0, "baseColors[^]]*16777215"]}, {"hold": "openblocks:paint_brush[custom_data={color:255}]"}, {"use": "openblocks:paint_brush[custom_data={color:255}]", "on": [0, 0, 0]}, {"wait": 2}, {"expect_data": [0, 0, 0, "baseColors[^]]*255"]}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

durability_left 24 read instead; passes in pa1/pa2.
