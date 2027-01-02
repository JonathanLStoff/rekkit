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

# openblocks.contract/block_placer.json: replace 'block placer opens its 9-slot screen from its block'

Only the way there: `menu` answers no positions, `ui` does (bounds in a 480 x 270 window), and without an expect_photo the run hangs. Shift-click and sneaking added. Paste: {"name": "block placer opens its 9-slot screen from its block", "level": 2, "covers": ["opens its 9-slot GUI (176 x 167) from its block, title openblocks.gui.blockplacer; slots at (62, 18) step 18 in a 3 x 3 grid, player inventory at (8, 85) and hotbar at (8, 143)"], "steps": [{"setblock": [0, 2, 0, "openblocks:block_placer[facing=down]"]}, {"wait": 2}, {"interact": [0, 2, 0]}, {"wait": 5}, {"ctl": ["screen"], "expect": "\"screen\"\\W+(container|station|mod|book)\\b"}, {"ctl": ["ui"], "expect": "\\[214\\.0, 69\\.0, 16\\.0, 16\\.0\\][^\\[]*\"slot-300\""}, {"ctl": ["ui"], "expect": "\\[250\\.0, 105\\.0, 16\\.0, 16\\.0\\][^\\[]*\"slot-308\""}, {"ctl": ["ui"], "expect": "\\[160\\.0, 136\\.0, 16\\.0, 16\\.0\\][^\\[]*\"slot-9\""}, {"ctl": ["ui"], "expect": "\\[160\\.0, 194\\.0, 16\\.0, 16\\.0\\][^\\[]*\"slot-0\""}, {"expect_photo": {"name": "placer_open", "min_colors": 8}}, {"ctl": ["close"]}, {"wait": 3}, {"hold": "minecraft:dirt"}, {"interact": [0, 2, 0], "keep": true}, {"wait": 5}, {"ctl": ["screen"], "expect": "\"screen\"\\W+(container|station|mod|book)\\b"}, {"key": "shift", "action": "down"}, {"wait": 3}, {"click_at": [16, 151], "size": [176, 167]}, {"wait": 5}, {"key": "shift", "action": "up"}, {"ctl": ["close"]}, {"wait": 3}, {"expect_container": [0, 2, 0, "minecraft:dirt", "==1"]}, {"expect_item": ["minecraft:dirt", "==0"]}, {"key": "shift", "action": "down"}, {"wait": 5}, {"interact": [0, 2, 0]}, {"wait": 5}, {"ctl": ["screen"], "expect": "\"screen\"\\W+playing\\b"}, {"key": "shift", "action": "up"}]}

## Resolution

### 2026-12-30T09:31:10Z · @conductor

Played in a window with 'ui'; passes (wa2).
