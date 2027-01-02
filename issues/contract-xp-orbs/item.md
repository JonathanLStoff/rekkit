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

# contract: XP orbs are picked up by the player beside the hopper (three scenarios)

In 'a 20-point XP orb ...', 'a 100-point XP orb ...' and 'a full tank of 1700 mB refuses ...' the player takes the orb first (jjm1). Put {"command": "gamemode spectator @s"} as the first step of each, nothing else changed in the first and third. In the 100-point one the last step is also {"ctl": ["command", "data get entity @e[type=experience_orb,sort=nearest,limit=1]"], "expect": "Value\\W+15(?![0-9])", "at": [0, 0, 0]}. Passed so in jjm2 and jjm5. Whole objects: run jj.py and then fix.py in target/fleet/scratch/openblocks-machines, names 'jj fix ...' in zz_machines.json.

## Resolution

### 2026-12-30T21:59:30Z · @conductor

The orb scenarios keep the player away from the orbs now and passed in jl1 (commit 7c26c0e0d).
