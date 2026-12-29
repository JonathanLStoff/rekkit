---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# control panel contract has no GUI size: the screen uses the 176x166 default

planning/mods/icbm.contract/launcher_control_panel_t2.json gui has title, slots and gauges only; the Java GUI size is 'not found' (launchers.md:92). The harness compares slot positions, so the size should be written into the contract by the test-smith.
