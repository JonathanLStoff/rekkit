---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: downright-abject-wax
---

# Read EnergyManager for the gearbox step cost

TileFarmGearbox calls consumeEnergyToDoWork(4, 200) and the store is EnergyManager(200, 10000); the argument meaning is not read. Confirm in engines-powered-base before the gearbox glue is built.
