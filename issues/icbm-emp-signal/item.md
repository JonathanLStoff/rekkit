---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: EMP signal must drop missiles in radar range as items

mods/icbm/src/blasts/emp.rs EmpSignal emits only EmpBody and no missile act; mods/icbm/hooks/src/glue/blast.rs emp_body (line ~541) handles lit explosives only. Needs a missile act or missile-body handling, with missile.rs (drop_item line 432 is private).
