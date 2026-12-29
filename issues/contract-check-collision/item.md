---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# contract-check: collision box differs from drawn model

gun_turret, railgun, emp_tower, missile_coordinator, radar_station: original BlockTurret etc. set no bounds (full collision) but draw a larger model. No finished mod has a full-shape contract with element models, so the check and the contract format need a way to state collision separate from the drawn model (or a horizon shapes override).
