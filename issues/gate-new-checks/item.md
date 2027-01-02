---
created: 2026-12-26
updated: 2026-12-26
type: task
status: open
priority: high
epic: rekkit-core
labels:
- mod:rekkit_core
- step:8
---

# Make the gauge and proof checks block a mod from finishing

`make gui-gauges`, `make test-gaps` and `make contract-compare` run only when called. Until `contract_check.check` counts their problems, the stop gate and `make fleet-contract` do not see them and a mod can finish without them.

Not switched on yet: it would hold every ported mod open at once, buildrust and thermal_rustpansion (in progress) among them. A person decides when.

Also not enforced, only written in the role files: a builder must not edit `planning/mods/<id>.contract*/`, and a test writer must not read the other's folder. `scripts/fleet/guard.py` can refuse both.
