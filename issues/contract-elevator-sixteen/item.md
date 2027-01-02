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

# contract elevator: sixteen colour subtypes are held as their damage

The inventory reply leaves out damage 0, the item's default. This changes the expectation for damage 0 only: no damage shown means white. ItemElevator's damage is the colour's metadata, 0 for white. Corrected steps, played and passed: [{"hold": "openblocks:elevator[damage=0]"}, {"ctl": ["inventory"], "expect": "^(?!.*damage).*openblocks:elevator"}, {"hold": "openblocks:elevator[damage=1]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+1(?![0-9])"}, {"hold": "openblocks:elevator[damage=2]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+2(?![0-9])"}, {"hold": "openblocks:elevator[damage=3]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+3(?![0-9])"}, {"hold": "openblocks:elevator[damage=4]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+4(?![0-9])"}, {"hold": "openblocks:elevator[damage=5]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+5(?![0-9])"}, {"hold": "openblocks:elevator[damage=6]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+6(?![0-9])"}, {"hold": "openblocks:elevator[damage=7]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+7(?![0-9])"}, {"hold": "openblocks:elevator[damage=8]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+8(?![0-9])"}, {"hold": "openblocks:elevator[damage=9]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+9(?![0-9])"}, {"hold": "openblocks:elevator[damage=10]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+10(?![0-9])"}, {"hold": "openblocks:elevator[damage=11]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+11(?![0-9])"}, {"hold": "openblocks:elevator[damage=12]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+12(?![0-9])"}, {"hold": "openblocks:elevator[damage=13]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+13(?![0-9])"}, {"hold": "openblocks:elevator[damage=14]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+14(?![0-9])"}, {"hold": "openblocks:elevator[damage=15]"}, {"ctl": ["inventory"], "expect": "damage[^0-9]+15(?![0-9])"}]

## Resolution

### 2026-12-30T06:29:52Z · @conductor

The corrected steps are in the contract; passes in the game (runs trans11, trans12, f1).
