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

# openblocks: paint brush scenario "leaves the stone alone" contradicts the original

CHANGES WHAT IS EXPECTED. ItemPaintBrush.java:76-78 turns every block of PaintUtils' list into a canvas, and stone is on it; canvas.json's 'a brush on stone makes a canvas' says so too. The contract's `use` text needs the same change. Played, passes. Paste: {"name": "a coloured paint brush makes a canvas of a stone block, which it keeps and paints on the side clicked; obsidian, which cannot be painted, stays as it is [b]", "for": ["paint_brush"], "level": 3, "covers": ["use on a canvas side (sneak: all six sides) applies the colour through the canvas; use on another block recolours it to the nearest of the 16 colours (tolerance 16), or to nothing when none is near"], "steps": [{"setblock": [0, 0, 0, "minecraft:stone"]}, {"setblock": [1, 0, 0, "minecraft:obsidian"]}, {"hold": "openblocks:paint_brush[custom_data={color:255}]"}, {"use": "openblocks:paint_brush[custom_data={color:255}]", "on": [0, 0, 0]}, {"wait": 2}, {"expect_block": [0, 0, 0, "openblocks:canvas(?![a-z_])"]}, {"expect_data": [0, 0, 0, "paintedBlock\\W+minecraft:stone\\b"]}, {"expect_data": [0, 0, 0, "baseColors\\W+I;\\W+16777215\\W+16777215\\W+255\\W+16777215"]}, {"use": "openblocks:paint_brush[custom_data={color:255}]", "on": [1, 0, 0]}, {"wait": 2}, {"expect_block": [1, 0, 0, "obsidian"]}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Checked in ItemPaintBrush 76-78: stone becomes a canvas. Scenario renamed; passes in pa1/pa2.
