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

# openblocks contract pedometer: the two data-line scenarios must reset the walk first

The client keeps the walk of the scenario before, so the first click shows lines instead of starting. What is expected stays the same. In 'running right-click shows the data lines after walking twenty blocks [b]' and 'counts the distance walked while held in the hotbar [b]', after the first {"tp": [2, 0, 2]}, {"wait": 5}, Paste: {"key": "shift", "action": "down"}, {"wait": 5}, {"use_item": true}, {"wait": 5}, {"key": "shift", "action": "up"}, {"wait": 5}

## Resolution

### 2026-12-30T07:39:21Z · @conductor

The walk is reset first; both scenarios pass (gd2).
