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

# openblocks: paint brush stack size scenario reads a field the reply lacks

The inventory reply has no max_stack_size; two brushes given stay two stacks. Played, passes. Paste: {"name": "paint brush has stack size 1 and max damage 24", "for": ["paint_brush"], "level": 1, "covers": ["registered, stack size 1, max damage 24, no repair, creative tab"], "steps": [{"give": "openblocks:paint_brush"}, {"give": "openblocks:paint_brush"}, {"wait": 2}, {"expect_item": ["openblocks:paint_brush", "==2"]}, {"ctl": ["inventory"], "expect": "(?i)count\"?\\W+1\\b[\\s\\S]*count\"?\\W+1\\b"}, {"ctl": ["inventory"], "expect": "max_damage[^0-9]+24\\b"}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Two brushes stay two stacks; passes in pa1/pa2.
