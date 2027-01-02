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

# openblocks contract: 'facing east fills' lets the player pick the orbs up

The scenario counts orbs next to a player who collects them. What it expects is unchanged; the player is a spectator. Passed in xpN and xpO. Paste: [{"name": "facing east fills from the tank on its west side, and not from the tank on its east side (the wall opposite its facing)", "level": 4, "covers": ["needs a tank (or any fluid handler) behind it to fill from"], "steps": [{"command": "gamemode spectator"}, {"setblock": [0, 0, 0, "openblocks:tank"]}, {"ctl": ["command", "data merge block {x} {y} {z} {tank:{FluidName:\"xpjuice\",Amount:300,Capacity:16000}}"], "at": [0, 0, 0]}, {"setblock": [2, 0, 0, "openblocks:tank"]}, {"ctl": ["command", "data merge block {x} {y} {z} {tank:{FluidName:\"xpjuice\",Amount:300,Capacity:16000}}"], "at": [2, 0, 0]}, {"setblock": [1, 0, 0, "openblocks:xpshower[facing=east]"]}, {"wait": 7}, {"expect_block": [1, 0, 0, "facing[^a-z]+east"]}, {"expect_data": [0, 0, 0, "Empty"]}, {"expect_data": [2, 0, 0, "Amount\\W+300(?![0-9])"]}, {"expect_entity": ["openblocks:xp_orb_no_fly", ">=1"], "radius": 4}]}]

## Resolution

### 2026-12-30T08:09:31Z · @conductor

Steps pasted, the player is a spectator; passes (xq0-xq2).
