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

# openblocks contract slimalyzer: two scenarios read damage, the state is in custom_model_data

Decision 19 keeps the kind in custom_model_data float 0, never in damage, and `ctl inventory` shows neither. What is expected stays the same; only how it is read changes. The full corrected steps are in target/fleet/scratch/zz1.py (writes them as JSON), also perhaps target/fleet/scratch/zz_slim.json: scenarios zzslim one chunk in ten, zzslim two stacks. The second one, Paste: [{"command": "item replace entity @s hotbar.0 with openblocks:slimalyzer[custom_model_data={floats:[1.0f]}]"}, {"command": "item replace entity @s hotbar.8 with openblocks:slimalyzer"}, {"wait": 5}, {"ctl": ["command", "data get entity @s Inventory"], "expect": "^(?=[\\s\\S]*openblocks:slimalyzer[\\s\\S]*openblocks:slimalyzer)(?:(?![\\s\\S]*floats)|[\\s\\S]*floats[\\s\\S]*floats)"}]. In the first, hold ten slimalyzers and replace each {"ctl": ["inventory"], "save": ...} by, Paste: {"ctl": ["command", "data get entity @s SelectedItem"], "save": {"name": "c0", "regex": "(?:(?=[\\s\\S]*floats)[\\s\\S]*?floats\\W+|(?![\\s\\S]*floats)[\\s\\S]*?count\\W+1)(\\d)"}} (c1, c2 and so on), after {"command": "item replace entity @s weapon.mainhand with openblocks:slimalyzer 10"}.

## Resolution

### 2026-12-30T07:39:21Z · @conductor

Both scenarios read custom_model_data now and pass (gf1, ge1).
