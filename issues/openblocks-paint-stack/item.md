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

# openblocks: paint can stack size scenario reads a field the reply lacks

The inventory reply has no max_stack_size; two cans given stay two stacks. Played, passes. Paste: {"name": "paint can item has max stack 1 and shows damage 30 minus its amount", "for": ["paintcan"], "level": 3, "covers": ["item max stack 1, durability 30, damage shown = 30 - amount; tooltip shows the colour as #RRGGBB"], "steps": [{"hold": "openblocks:paintcan[custom_data={color:255,amount:12}]"}, {"ctl": ["inventory"], "expect": "\"damage\": 18"}, {"command": "clear @s"}, {"give": "openblocks:paintcan"}, {"give": "openblocks:paintcan"}, {"wait": 2}, {"expect_item": ["openblocks:paintcan", "==2"]}, {"ctl": ["inventory"], "expect": "(?i)count\"?\\W+1\\b[\\s\\S]*count\"?\\W+1\\b"}]}

## Resolution

### 2026-12-30T13:05:20Z · @conductor

Two cans stay two stacks; passes in pa1/pa2.
