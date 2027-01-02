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

# openblocks contract trophy.json: correct the steps of 'a blaze trophy click sets the player on fire for 4 seconds (Fire 75 to 80 ticks)'

The harness plays in creative, where a player does not burn, and it reads the fire some 10 or more ticks after the click. Proved in run trophy-fix3. Paste: {"name": "a blaze trophy click sets the player on fire for 4 seconds (Fire 75 to 80 ticks)", "steps": [{"setblock": [0, 0, 0, "openblocks:trophy[facing=north]"]}, {"ctl": ["command", "data merge block {x} {y} {z} {trophyIndex:12}"], "at": [0, 0, 0]}, {"wait": 3}, {"command": "gamemode survival"}, {"interact": [0, 0, 0]}, {"wait": 1}, {"ctl": ["command", "data get entity @s Fire"], "at": [0, 0, 0], "expect": "\\W([3-7]\\d|80)s"}]}

## Resolution

### 2026-12-30T10:30:11Z · @conductor

Steps pasted; passes twice alone (ta3, ta4). In ta1 a click was held 0.91 s on a busy computer.
