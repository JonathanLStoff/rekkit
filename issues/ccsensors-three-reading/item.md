---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# ccrustsensors: three reading_engine scenarios of .contract contradict the lead's decisions

'range on two axes' (range 3 finds a chest further off) and 'range 50 looks 10 far' both use the Inventory card, which always looks 2 far; 'nothing in range' expects 'No Available Targets.' where an Inventory card answers nothing at all. SensorModule_INV line 11 has its own range and lines 67 to 106 give the empty list. The attribute text in ccrustsensors.features.json and spec 2.4 need the same correction. They will fail in the harness; .contract_b already agrees with the code.
