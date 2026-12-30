---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: achingly-humdrum-wall
closed: 2026-12-28
---

# rustbm: confirm who owns defuser.json contract (missiles-contract-a-11/b-11 and radar_emp-contract-*-items-2)

Two slices write planning/mods/icbm.contract(_b)/defuser.json; radar_emp ordered after missiles, so the defuser contract is decided by the Java in the radar_emp slice; the missiles ticket should drop defuser or keep the file once.

## Resolution

### 2026-12-28T08:14:50Z · @issuectl

radar_emp owns the defuser contract.
